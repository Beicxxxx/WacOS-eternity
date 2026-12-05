//! MTP (Media Transfer Protocol) via WPD (Windows Portable Devices): a camada que o Finder usa
//! para mostrar telefones e cartões ligados por USB.
//!
//! Nada aqui entra em pânico: as falhas viram Err(String) e listar_dispositivos devolve um Vec
//! vazio, porque quem chama é a interface do Finder e não pode cair por causa de um aparelho
//! esquisito. Os identificadores e os nomes vêm em UTF-16 do COM; a conversão usa
//! from_utf16_lossy para não falhar em aparelho que manda texto torto.
//!
//! Os bindings do windows 0.58 não trazem PORTABLE_DEVICE_CREATE_INFO nem WPD_OBJECT_IS_FOLDER,
//! então a informação do cliente vai num IPortableDeviceValues e o "é pasta" sai do
//! WPD_OBJECT_CONTENT_TYPE (pasta ou objeto funcional, que é como a raiz do cartão aparece).

use std::ffi::c_void;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::ptr;

use windows::core::{GUID, PCWSTR, PWSTR};
use windows::Win32::Devices::PortableDevices::*;
use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, RPC_E_CHANGED_MODE};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED, STGC_DEFAULT, STGM_READ, IStream,
};

use crate::{from_w, pc, wz};

/// Nome que o aparelho vê no WPD_CLIENT_NAME; aparece em alguns menus do próprio telefone.
const NOME_CLIENTE: &str = "WacOS";
/// Tamanho do lote de IEnumPortableDeviceObjectIDs::Next.
const LOTE_OBJETOS: usize = 16;

/// Um telefone ou aparelho de mídia que o WPD enxergou.
#[derive(Clone, Debug)]
pub struct Dispositivo {
    /// Identificador PnP que o IPortableDevice::Open espera.
    pub id: String,
    /// Nome amigável mostrado no Finder.
    pub nome: String,
}

/// Uma entrada de diretório do aparelho.
#[derive(Clone, Debug)]
pub struct Objeto {
    /// Identificador do objeto dentro do aparelho (o "caminho" do MTP).
    pub id: String,
    pub nome: String,
    pub pasta: bool,
    pub tamanho: u64,
}

/// Inicializa o COM nesta thread e desinicializa na saída, mas só se foi ela quem inicializou.
struct ComDaThread {
    ativo: bool,
}

impl ComDaThread {
    fn novo() -> Result<Self, String> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            if hr == RPC_E_CHANGED_MODE {
                // A thread já estava em STA/MTA por conta de outro módulo: segue sem
                // desinicializar, senão derrubaria o COM de quem chegou primeiro.
                return Ok(Self { ativo: false });
            }
            if hr.is_err() {
                return Err(format!("CoInitializeEx falhou: 0x{:08X}", hr.0));
            }
            // S_OK (inicializou agora) e S_FALSE (já estava inicializado) contam referência e
            // exigem o CoUninitialize correspondente.
            Ok(Self { ativo: true })
        }
    }
}

impl Drop for ComDaThread {
    fn drop(&mut self) {
        if self.ativo {
            unsafe { CoUninitialize() };
        }
    }
}

/// Sessão aberta com um aparelho: fecha no Drop, sempre, inclusive quando a operação falhou.
struct Sessao {
    dispositivo: IPortableDevice,
    _com: ComDaThread,
}

impl Sessao {
    fn abrir(dispositivo_id: &str, acesso: u32) -> Result<Self, String> {
        let com = ComDaThread::novo()?;
        unsafe {
            let dispositivo: IPortableDevice =
                CoCreateInstance(&PortableDevice, None, CLSCTX_INPROC_SERVER)
                    .map_err(|e| format!("não foi possível criar o PortableDevice: {e}"))?;
            let id = wz(dispositivo_id);
            let info = info_cliente(acesso)?;
            dispositivo
                .Open(pc(&id), &info)
                .map_err(|e| format!("Open falhou para o aparelho {dispositivo_id}: {e}"))?;
            Ok(Self {
                dispositivo,
                _com: com,
            })
        }
    }
}

impl Drop for Sessao {
    fn drop(&mut self) {
        unsafe {
            let _ = self.dispositivo.Close();
        }
    }
}

/// Lista os aparelhos MTP ligados agora. Nunca falha: sem aparelho, sem COM ou com erro, devolve
/// um Vec vazio (o motivo vai para o stderr, que no Finder não aparece).
pub fn listar_dispositivos() -> Vec<Dispositivo> {
    match listar_dispositivos_interno() {
        Ok(lista) => lista,
        Err(erro) => {
            eprintln!("wpd: {erro}");
            Vec::new()
        }
    }
}

fn listar_dispositivos_interno() -> Result<Vec<Dispositivo>, String> {
    let _com = ComDaThread::novo()?;
    unsafe {
        let gerenciador: IPortableDeviceManager =
            CoCreateInstance(&PortableDeviceManager, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("não foi possível criar o PortableDeviceManager: {e}"))?;

        let mut quantidade = 0u32;
        gerenciador
            .GetDevices(ptr::null_mut(), &mut quantidade)
            .map_err(|e| format!("GetDevices (contagem) falhou: {e}"))?;
        if quantidade == 0 {
            return Ok(Vec::new());
        }

        let mut ids: Vec<PWSTR> = (0..quantidade).map(|_| PWSTR::null()).collect();
        let mut obtidos = quantidade;
        let resultado = gerenciador.GetDevices(ids.as_mut_ptr(), &mut obtidos);

        let mut lista = Vec::new();
        for (indice, id) in ids.iter().enumerate() {
            if id.is_null() {
                continue;
            }
            // Mesmo quando a segunda chamada falhou no meio, o que veio alocado tem de sair daqui.
            if resultado.is_ok() && indice < obtidos as usize {
                let nome = nome_do_dispositivo(&gerenciador, PWSTR(id.0));
                let ident = String::from_utf16_lossy(id.as_wide());
                lista.push(Dispositivo { id: ident, nome });
            }
            CoTaskMemFree(Some(id.0 as *const c_void));
        }

        resultado.map_err(|e| format!("GetDevices falhou: {e}"))?;
        Ok(lista)
    }
}

fn nome_do_dispositivo(gerenciador: &IPortableDeviceManager, id: PWSTR) -> String {
    unsafe {
        let mut tamanho = 0u32;
        let _ = gerenciador.GetDeviceFriendlyName(PCWSTR(id.0), PWSTR::null(), &mut tamanho);
        if tamanho == 0 {
            return String::new();
        }
        let mut buffer = vec![0u16; tamanho as usize + 1];
        if gerenciador
            .GetDeviceFriendlyName(PCWSTR(id.0), PWSTR(buffer.as_mut_ptr()), &mut tamanho)
            .is_err()
        {
            return String::new();
        }
        from_w(&buffer)
    }
}

/// Lista o conteúdo de uma pasta do aparelho. Para a raiz use "DEVICE" como objeto_id (ou string
/// vazia, que vira "DEVICE" aqui).
pub fn listar_pasta(dispositivo_id: &str, objeto_id: &str) -> Result<Vec<Objeto>, String> {
    let pai = if objeto_id.trim().is_empty() {
        "DEVICE"
    } else {
        objeto_id
    };
    let sessao = Sessao::abrir(dispositivo_id, GENERIC_READ.0)?;
    unsafe {
        let conteudo = sessao
            .dispositivo
            .Content()
            .map_err(|e| format!("Content falhou: {e}"))?;
        let enumerador = conteudo
            .EnumObjects(0, pc(&wz(pai)), None::<&IPortableDeviceValues>)
            .map_err(|e| format!("EnumObjects falhou para {pai}: {e}"))?;
        let propriedades = conteudo
            .Properties()
            .map_err(|e| format!("Properties falhou: {e}"))?;
        let chaves = chaves_objeto()?;

        let mut lista = Vec::new();
        let mut buffer: Vec<PWSTR> = (0..LOTE_OBJETOS).map(|_| PWSTR::null()).collect();
        loop {
            for slot in buffer.iter_mut() {
                *slot = PWSTR::null();
            }
            let mut obtidos = 0u32;
            let hr = enumerador.Next(buffer.as_mut_slice(), &mut obtidos);
            if hr.is_err() {
                liberar_ids(&buffer, obtidos as usize);
                return Err(format!("Next falhou listando {pai}: 0x{:08X}", hr.0));
            }
            if obtidos == 0 {
                break;
            }
            let mut total = obtidos as usize;
            if total > buffer.len() {
                total = buffer.len();
            }
            for id in buffer.iter().take(total) {
                if id.is_null() {
                    continue;
                }
                if let Some(objeto) = ler_objeto(&propriedades, &chaves, PWSTR(id.0)) {
                    lista.push(objeto);
                }
                CoTaskMemFree(Some(id.0 as *const c_void));
            }
            // Menos que o lote pedido significa que a enumeração acabou.
            if total < buffer.len() {
                break;
            }
        }
        Ok(lista)
    }
}

/// Baixa um objeto do aparelho para destino. Grava num .part ao lado e só renomeia no fim, para
/// não deixar arquivo pela metade com o nome bom.
pub fn baixar(dispositivo_id: &str, objeto_id: &str, destino: &Path) -> Result<(), String> {
    let sessao = Sessao::abrir(dispositivo_id, GENERIC_READ.0)?;
    unsafe { baixar_com_sessao(&sessao.dispositivo, objeto_id, destino) }
}

unsafe fn baixar_com_sessao(
    dispositivo: &IPortableDevice,
    objeto_id: &str,
    destino: &Path,
) -> Result<(), String> {
    let conteudo = dispositivo
        .Content()
        .map_err(|e| format!("Content falhou: {e}"))?;
    let recursos = conteudo
        .Transfer()
        .map_err(|e| format!("Transfer falhou: {e}"))?;

    let mut tamanho_otimo = 0u32;
    let mut fluxo: Option<IStream> = None;
    recursos
        .GetStream(
            pc(&wz(objeto_id)),
            &WPD_RESOURCE_DEFAULT,
            STGM_READ.0,
            &mut tamanho_otimo,
            &mut fluxo,
        )
        .map_err(|e| format!("GetStream falhou para {objeto_id}: {e}"))?;
    let fluxo = fluxo.ok_or_else(|| format!("GetStream não devolveu fluxo para {objeto_id}"))?;

    let parcial = caminho_parcial(destino);
    let mut arquivo = File::create(&parcial)
        .map_err(|e| format!("não foi possível criar {}: {e}", parcial.display()))?;
    let mut buffer = vec![0u8; tamanho_do_lote(tamanho_otimo)];
    loop {
        let mut lidos = 0u32;
        let hr = fluxo.Read(
            buffer.as_mut_ptr() as *mut c_void,
            buffer.len() as u32,
            Some(&mut lidos),
        );
        if hr.is_err() {
            drop(arquivo);
            let _ = std::fs::remove_file(&parcial);
            return Err(format!("Read falhou em {objeto_id}: 0x{:08X}", hr.0));
        }
        if lidos == 0 {
            break;
        }
        if let Err(e) = arquivo.write_all(&buffer[..lidos as usize]) {
            drop(arquivo);
            let _ = std::fs::remove_file(&parcial);
            return Err(format!("falha ao gravar {}: {e}", parcial.display()));
        }
    }
    drop(arquivo);
    std::fs::rename(&parcial, destino).map_err(|e| {
        format!(
            "não foi possível renomear {} para {}: {e}",
            parcial.display(),
            destino.display()
        )
    })
}

/// Envia um arquivo local para uma pasta do aparelho. O nome que aparece no telefone é o
/// parâmetro nome.
pub fn enviar(
    dispositivo_id: &str,
    pasta_id: &str,
    origem: &Path,
    nome: &str,
) -> Result<(), String> {
    let sessao = Sessao::abrir(dispositivo_id, GENERIC_READ.0 | GENERIC_WRITE.0)?;
    unsafe { enviar_com_sessao(&sessao.dispositivo, pasta_id, origem, nome) }
}

unsafe fn enviar_com_sessao(
    dispositivo: &IPortableDevice,
    pasta_id: &str,
    origem: &Path,
    nome: &str,
) -> Result<(), String> {
    let tamanho = std::fs::metadata(origem)
        .map_err(|e| format!("não foi possível ler {}: {e}", origem.display()))?
        .len();
    let conteudo = dispositivo
        .Content()
        .map_err(|e| format!("Content falhou: {e}"))?;

    let valores: IPortableDeviceValues =
        CoCreateInstance(&PortableDeviceValues, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("não foi possível criar PortableDeviceValues: {e}"))?;
    valores
        .SetStringValue(&WPD_OBJECT_PARENT_ID, pc(&wz(pasta_id)))
        .map_err(|e| format!("WPD_OBJECT_PARENT_ID falhou: {e}"))?;
    valores
        .SetStringValue(&WPD_OBJECT_NAME, pc(&wz(nome)))
        .map_err(|e| format!("WPD_OBJECT_NAME falhou: {e}"))?;
    valores
        .SetStringValue(&WPD_OBJECT_ORIGINAL_FILE_NAME, pc(&wz(nome)))
        .map_err(|e| format!("WPD_OBJECT_ORIGINAL_FILE_NAME falhou: {e}"))?;
    valores
        .SetUnsignedLargeIntegerValue(&WPD_OBJECT_SIZE, tamanho)
        .map_err(|e| format!("WPD_OBJECT_SIZE falhou: {e}"))?;
    valores
        .SetGuidValue(&WPD_OBJECT_CONTENT_TYPE, &WPD_CONTENT_TYPE_GENERIC_FILE)
        .map_err(|e| format!("WPD_OBJECT_CONTENT_TYPE falhou: {e}"))?;

    let mut fluxo: Option<IStream> = None;
    let mut tamanho_otimo = 0u32;
    let mut cookie = PWSTR::null();
    let criacao = conteudo.CreateObjectWithPropertiesAndData(
        &valores,
        &mut fluxo,
        &mut tamanho_otimo,
        &mut cookie,
    );
    // O cookie é memória do COM: sai mesmo quando a criação falha.
    if !cookie.is_null() {
        CoTaskMemFree(Some(cookie.0 as *const c_void));
    }
    criacao.map_err(|e| format!("CreateObjectWithPropertiesAndData falhou para {nome}: {e}"))?;
    let fluxo = fluxo.ok_or_else(|| {
        format!("CreateObjectWithPropertiesAndData não devolveu fluxo para {nome}")
    })?;

    let mut arquivo = File::open(origem)
        .map_err(|e| format!("não foi possível abrir {}: {e}", origem.display()))?;
    let mut buffer = vec![0u8; tamanho_do_lote(tamanho_otimo)];
    let mut total = 0u64;
    loop {
        let lidos = match arquivo.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => {
                let _ = fluxo.Revert();
                return Err(format!("falha ao ler {}: {e}", origem.display()));
            }
        };
        let mut escritos = 0u32;
        let hr = fluxo.Write(
            buffer.as_ptr() as *const c_void,
            lidos as u32,
            Some(&mut escritos),
        );
        if hr.is_err() || escritos as usize != lidos {
            let _ = fluxo.Revert();
            return Err(format!(
                "Write falhou em {nome}: 0x{:08X} ({} de {} bytes)",
                hr.0, escritos, lidos
            ));
        }
        total += lidos as u64;
    }
    if total != tamanho {
        let _ = fluxo.Revert();
        return Err(format!(
            "o arquivo {nome} mudou durante o envio: {total} de {tamanho} bytes"
        ));
    }
    fluxo
        .Commit(STGC_DEFAULT)
        .map_err(|e| format!("Commit falhou para {nome}: {e}"))
}

/// Monta o IPortableDeviceValues que o IPortableDevice::Open usa no lugar do
/// PORTABLE_DEVICE_CREATE_INFO (que os bindings 0.58 não têm).
unsafe fn info_cliente(acesso: u32) -> Result<IPortableDeviceValues, String> {
    let valores: IPortableDeviceValues =
        CoCreateInstance(&PortableDeviceValues, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("não foi possível criar PortableDeviceValues: {e}"))?;
    valores
        .SetStringValue(&WPD_CLIENT_NAME, pc(&wz(NOME_CLIENTE)))
        .map_err(|e| format!("WPD_CLIENT_NAME falhou: {e}"))?;
    valores
        .SetUnsignedIntegerValue(&WPD_CLIENT_MAJOR_VERSION, 1)
        .map_err(|e| format!("WPD_CLIENT_MAJOR_VERSION falhou: {e}"))?;
    valores
        .SetUnsignedIntegerValue(&WPD_CLIENT_MINOR_VERSION, 0)
        .map_err(|e| format!("WPD_CLIENT_MINOR_VERSION falhou: {e}"))?;
    valores
        .SetUnsignedIntegerValue(&WPD_CLIENT_DESIRED_ACCESS, acesso)
        .map_err(|e| format!("WPD_CLIENT_DESIRED_ACCESS falhou: {e}"))?;
    Ok(valores)
}

/// A coleção de chaves que as propriedades de um objeto precisam.
unsafe fn chaves_objeto() -> Result<IPortableDeviceKeyCollection, String> {
    let chaves: IPortableDeviceKeyCollection =
        CoCreateInstance(&PortableDeviceKeyCollection, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("não foi possível criar PortableDeviceKeyCollection: {e}"))?;
    for chave in [&WPD_OBJECT_NAME, &WPD_OBJECT_CONTENT_TYPE, &WPD_OBJECT_SIZE] {
        chaves
            .Add(chave)
            .map_err(|e| format!("Add de propriedade falhou: {e}"))?;
    }
    Ok(chaves)
}

/// Lê nome, tipo e tamanho de um objeto. Devolve None quando nem as propriedades básicas vêm,
/// para a listagem não parar por causa de um objeto bizarro.
unsafe fn ler_objeto(
    propriedades: &IPortableDeviceProperties,
    chaves: &IPortableDeviceKeyCollection,
    id: PWSTR,
) -> Option<Objeto> {
    let valores = propriedades.GetValues(PCWSTR(id.0), chaves).ok()?;

    let nome = match valores.GetStringValue(&WPD_OBJECT_NAME) {
        Ok(bruto) if !bruto.is_null() => {
            let texto = String::from_utf16_lossy(bruto.as_wide());
            CoTaskMemFree(Some(bruto.0 as *const c_void));
            texto
        }
        _ => String::new(),
    };

    let tipo = valores
        .GetGuidValue(&WPD_OBJECT_CONTENT_TYPE)
        .unwrap_or_else(|_| GUID::from_u128(0));
    let pasta = mesmo_guid(&tipo, &WPD_CONTENT_TYPE_FOLDER)
        || mesmo_guid(&tipo, &WPD_CONTENT_TYPE_FUNCTIONAL_OBJECT);

    let tamanho = valores
        .GetUnsignedLargeIntegerValue(&WPD_OBJECT_SIZE)
        .unwrap_or(0);

    let ident = String::from_utf16_lossy(id.as_wide());
    let nome = if nome.is_empty() { ident.clone() } else { nome };
    Some(Objeto {
        id: ident,
        nome,
        pasta,
        tamanho,
    })
}

fn mesmo_guid(a: &GUID, b: &GUID) -> bool {
    a.data1 == b.data1
        && a.data2 == b.data2
        && a.data3 == b.data3
        && a.data4 == b.data4
}

fn liberar_ids(buffer: &[PWSTR], quantidade: usize) {
    for id in buffer.iter().take(quantidade) {
        if !id.is_null() {
            unsafe { CoTaskMemFree(Some(id.0 as *const c_void)) };
        }
    }
}

/// Caminho temporário ao lado do destino: arquivo.ext.part.
fn caminho_parcial(destino: &Path) -> PathBuf {
    let mut nome = destino.as_os_str().to_os_string();
    nome.push(".part");
    PathBuf::from(nome)
}

/// Tamanho de leitura/escrita: o que o aparelho sugere, limitado a algo sensato.
fn tamanho_do_lote(sugerido: u32) -> usize {
    let n = if sugerido == 0 {
        1 << 20
    } else {
        sugerido as usize
    };
    n.clamp(64 * 1024, 8 * 1024 * 1024)
}
