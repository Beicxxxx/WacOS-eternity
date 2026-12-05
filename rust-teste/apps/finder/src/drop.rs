//! drop.cpp + a parte de arrastar do main.cpp. Soltar arquivos: sobre uma pasta (no conteúdo ou na barra lateral) tudo
//! vai para o IDropTarget do próprio Windows (copiar/mover/atalho, conflitos e progresso como no Explorador); entre dois
//! favoritos, a pasta solta vira favorito; sobre uma etiqueta, os itens ganham a etiqueta. Parado sobre uma pasta, ela
//! pisca e abre (pastas com mola). Arrastar para fora: SHDoDragDrop com a imagem do ícone.
#![allow(dead_code, non_snake_case)]

use std::cell::RefCell;

use comum::windows::core::*;
use comum::windows::Win32::Foundation::*;
use comum::windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use comum::windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use comum::windows::Win32::Graphics::Gdi::*;
use comum::windows::Win32::System::Com::*;
use comum::windows::Win32::System::DataExchange::*;
use comum::windows::Win32::System::Memory::*;
use comum::windows::Win32::System::Ole::*;
use comum::windows::Win32::System::SystemInformation::GetTickCount;
use comum::windows::Win32::UI::Shell::*;
use comum::windows::Win32::UI::WindowsAndMessaging::{SetTimer, SW_SHOWNORMAL};
use comum::*;

use crate::base::*;
use crate::estado::*;
use crate::pasta::*;
use crate::shellmenu;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum SpotKind {
    #[default]
    None,
    Folder,
    SidebarInsert,
    Tag,
}
#[derive(Clone, Default)]
pub struct DropSpot {
    pub kind: SpotKind,
    /// Folder: pasta que recebe os arquivos
    pub path: String,
    /// SidebarInsert: posição nos favoritos; Tag: etiqueta
    pub index: i32,
    /// item do conteúdo destacado
    pub item: i32,
    /// linha da barra lateral destacada
    pub row: i32,
    /// trecho da barra de caminho destacado
    pub seg: i32,
    /// Folder sobre um programa (.exe, .bat...): ele abre com os arquivos (issue #208)
    pub programa: bool,
}
fn spot() -> DropSpot {
    DropSpot { index: -1, item: -1, row: -1, seg: -1, ..Default::default() }
}
pub fn drop_spot_at(px: POINT) -> DropSpot {
    let mut d = spot();
    let p = pt(px.x as f32 / s().scale, px.y as f32 / s().scale);
    let row = hit_side_row(p);
    if row >= 0 && !s().side[row as usize].header {
        let e = s().side[row as usize].clone();
        d.row = row;
        if e.tag >= 0 && (e.tag as usize) < crate::tags::COUNT {
            d.kind = SpotKind::Tag;
            d.index = e.tag;
            return d;
        }
        if e.fav >= 0 {
            // perto da borda de um favorito: insere ali; no meio: solta dentro da pasta
            let rel = (p.y - side_row_top(row as usize)) / s().lay.side_row_h;
            if !(0.28..=0.72).contains(&rel) {
                d.kind = SpotKind::SidebarInsert;
                d.index = e.fav + if rel > 0.72 { 1 } else { 0 };
                d.row = -1;
                return d;
            }
        }
        d.kind = SpotKind::Folder;
        d.path = e.path;
        return d;
    }
    for (k, seg) in s().path_segs.iter().enumerate() {
        // barra de caminho: soltar num trecho manda para aquela pasta (issue #152)
        if !inr(&seg.rect, p) {
            continue;
        }
        if s().own_drag && crate::base::same_path(&seg.path, &s().folder) {
            return d; // na própria pasta de origem não faz nada
        }
        d.kind = SpotKind::Folder;
        d.path = seg.path.clone();
        d.seg = k as i32;
        return d;
    }
    if !inr(&content_rect(), p) {
        return d;
    }
    let i = hit_item(p);
    if i >= 0 && s().items[i as usize].dir {
        if s().own_drag && s().items[i as usize].sel {
            return d; // pasta sobre ela mesma
        }
        d.kind = SpotKind::Folder;
        d.path = s().items[i as usize].path.clone();
        d.item = i;
        return d;
    }
    // issue #208: arquivos soltos sobre um programa ou script abrem nele (como no Explorador): o alvo de soltar do
    // próprio Windows para o arquivo cuida disso (passa os caminhos como argumentos)
    if i >= 0 && !s().items[i as usize].sel {
        let path = &s().items[i as usize].path;
        let ext = path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
        if ["exe", "bat", "cmd", "com", "lnk", "ps1", "vbs", "js", "py"].contains(&ext.as_str()) {
            d.kind = SpotKind::Folder;
            d.path = path.clone();
            d.item = i;
            d.programa = true;
            return d;
        }
    }
    if !s().own_drag && !s().folder.is_empty() {
        d.kind = SpotKind::Folder;
        d.path = s().folder.clone(); // na própria pasta de origem não faz nada
    }
    d
}
pub fn set_drop_feedback(sp: &DropSpot) {
    let insert = if sp.kind == SpotKind::SidebarInsert { sp.index } else { -1 };
    if sp.item != s().drop_hi || sp.row != s().drop_side_row || insert != s().side_insert || sp.seg != s().drop_seg {
        s().drop_hi = sp.item;
        s().drop_side_row = sp.row;
        s().drop_seg = sp.seg;
        s().side_insert = insert;
        crate::invalidate();
    }
}
pub fn drop_custom(sp: &DropSpot, paths: &[String]) {
    match sp.kind {
        SpotKind::SidebarInsert => {
            let mut at = sp.index;
            for p in paths {
                if is_dir(p) {
                    crate::lateral::add_favorite(p, at);
                    at += 1;
                }
            }
        }
        SpotKind::Tag => crate::acoes::set_tag(paths, sp.index, true),
        _ => {}
    }
}
/// issue #208: soltar arquivos sobre um programa abre o programa com eles, como no Explorador. O alvo de soltar do
/// Windows para o próprio arquivo resolve os programas comuns, mas não existe para .bat/.cmd: aqui os caminhos vão
/// como argumentos (entre aspas) e a pasta do programa é a pasta de trabalho.
fn run_program(program: &str, paths: &[String]) {
    if program.is_empty() || paths.is_empty() {
        return;
    }
    // caminho terminado em "\" fecharia as aspas ("C:\pasta\"): o "." atrás da barra resolve, como no menu do Finder
    let args: Vec<String> = paths.iter().map(|p| if p.ends_with('\\') { format!("\"{p}.\"") } else { format!("\"{p}\"") }).collect();
    let args = args.join(" ");
    let dir = parent(program);
    let (pw, aw, dw) = (wz(program), wz(&args), wz(&dir));
    unsafe {
        let _ = ShellExecuteW(s().hwnd, PCWSTR::null(), pc(&pw), pc(&aw), pc(&dw), SW_SHOWNORMAL);
    }
}
pub fn spring_load(path: &str) {
    navigate(path, true, "", false);
    crate::invalidate();
    unsafe {
        let _ = UpdateWindow(s().hwnd);
    }
}
fn paths_of(d: &IDataObject) -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let fe = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
        let Ok(mut m) = d.GetData(&fe) else { return out };
        let hg = m.u.hGlobal;
        let p = GlobalLock(hg);
        if !p.is_null() {
            let drop = HDROP(p);
            let n = DragQueryFileW(drop, 0xFFFFFFFF, None);
            for i in 0..n {
                let mut b = [0u16; 1024];
                let k = DragQueryFileW(drop, i, Some(&mut b));
                if k > 0 {
                    out.push(String::from_utf16_lossy(&b[..k as usize]));
                }
            }
            let _ = GlobalUnlock(hg);
        }
        ReleaseStgMedium(&mut m);
    }
    out
}
fn any_folder(paths: &[String]) -> bool {
    paths.iter().any(|p| is_dir(p))
}

// ---- enviar arquivos para um aparelho MTP (issue #209)
/// O "caminho" do MTP do Finder é "mtp:<aparelho>" na raiz do aparelho e "mtp:<aparelho>|<objeto>" dentro
/// dele (o mesmo formato que pasta.rs e vistas.rs usam). Aqui ele vira (aparelho, pasta) para o
/// comum::wpd::enviar: a raiz do aparelho é o objeto "DEVICE", que é o pai da raiz no WPD (o enviar não
/// traduz "" como o listar_pasta faz).
fn mtp_alvo(path: &str) -> Option<(String, String)> {
    let resto = path.strip_prefix("mtp:")?;
    let (dev, obj) = match resto.split_once('|') {
        Some((d, o)) => (d, o),
        None => (resto, ""),
    };
    if dev.is_empty() {
        return None;
    }
    let pasta = if obj.trim().is_empty() { "DEVICE".to_string() } else { obj.to_string() };
    Some((dev.to_string(), pasta))
}
/// Recado da thread do envio para a thread da interface: o flash só pode ser chamado lá (o estado global do
/// Finder não é seguro entre threads). A thread guarda o texto aqui e pede a recarga pelo timer T_RELOAD;
/// pasta.rs::reload mostra o recado.
static AVISO_MTP: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
pub fn tirar_aviso_mtp() -> Option<String> {
    AVISO_MTP.lock().ok().and_then(|mut g| g.take())
}
/// Soltar arquivos do disco sobre uma pasta do aparelho: o WPD não tem alvo de soltar do Windows (nada disso
/// vive no disco), então o envio sai numa thread e o soltar volta na hora como "copiar". Os que falharem viram
/// um recado (nada de caixa de diálogo) e a lista se relê pelo timer T_RELOAD quando a thread termina.
fn enviar_para_aparelho(alvo: &str, paths: &[String], hwnd: HWND) {
    let Some((dev, pasta)) = mtp_alvo(alvo) else { return };
    let mut arquivos: Vec<(String, String)> = Vec::new();
    let mut recusados: Vec<String> = Vec::new();
    for p in paths {
        let nome = file_name(p);
        if is_dir(p) {
            recusados.push(nome); // pasta não vai: o WPD envia arquivo por arquivo e não monta a árvore
        } else if !nome.is_empty() {
            arquivos.push((p.clone(), nome));
        }
    }
    if arquivos.is_empty() && recusados.is_empty() {
        return;
    }
    flash(&tr("Enviando para o aparelho…"));
    let h = hwnd.0 as isize;
    let dev_id = dev.clone();
    std::thread::spawn(move || {
        let mut erros: Vec<String> = recusados.iter().map(|n| format!("{n} ({})", tr("pasta não é enviada"))).collect();
        // o aparelho ainda está ligado? sem ele a lista do WPD vem vazia e nada de tentar arquivo por arquivo
        let online = comum::wpd::listar_dispositivos().iter().any(|d| d.id == dev_id);
        if online {
            for (origem, nome) in &arquivos {
                if let Err(e) = comum::wpd::enviar(&dev_id, &pasta, std::path::Path::new(origem), nome) {
                    erros.push(format!("{nome} ({e})"));
                }
            }
        } else {
            erros.push(tr("o aparelho não está mais ligado"));
        }
        if !erros.is_empty() {
            if let Ok(mut g) = AVISO_MTP.lock() {
                *g = Some(format!("{}{}", tr("Não foi possível enviar: "), erros.join("; ")));
            }
        }
        unsafe {
            // a mesma recarga que a notificação de pasta do Windows agenda (T_RELOAD, 150 ms): o timer chega na
            // thread da interface e ela relê a pasta, sem ninguém mexer no estado do Finder por aqui
            let _ = SetTimer(HWND(h as *mut _), crate::T_RELOAD, 150, None);
        }
    });
}

#[derive(Default)]
struct Dentro {
    data: Option<IDataObject>,
    paths: Vec<String>,
    inner: Option<IDropTarget>,
    inner_path: String,
    spring_path: String,
    spring_since: u32,
}
#[implement(IDropTarget)]
pub struct DropTarget {
    hwnd: HWND,
    helper: Option<IDropTargetHelper>,
    st: RefCell<Dentro>,
}
impl DropTarget {
    pub fn new(h: HWND) -> IDropTarget {
        let helper = unsafe { CoCreateInstance(&CLSID_DragDropHelper, None, CLSCTX_INPROC_SERVER).ok() };
        DropTarget { hwnd: h, helper, st: RefCell::new(Dentro::default()) }.into()
    }
}
impl DropTarget_Impl {
    fn spot_at(&self, p: &POINTL) -> DropSpot {
        let mut q = POINT { x: p.x, y: p.y };
        unsafe {
            let _ = ScreenToClient(self.hwnd, &mut q);
        }
        let sp = drop_spot_at(q);
        set_drop_feedback(&sp);
        sp
    }
    fn custom_effect(&self, sp: &DropSpot) -> DROPEFFECT {
        let st = self.st.borrow();
        match sp.kind {
            SpotKind::SidebarInsert if any_folder(&st.paths) => DROPEFFECT_LINK,
            SpotKind::Tag if !st.paths.is_empty() => DROPEFFECT_LINK,
            _ => DROPEFFECT_NONE,
        }
    }
    /// troca o alvo interno quando o cursor passa para outra pasta
    fn switch_to(&self, path: &str, keys: MODIFIERKEYS_FLAGS, pt_: &POINTL, allowed: DROPEFFECT) {
        let mut st = self.st.borrow_mut();
        if path == st.inner_path && (st.inner.is_some() || path.is_empty()) {
            return;
        }
        if let Some(i) = st.inner.take() {
            unsafe {
                let _ = i.DragLeave();
            }
        }
        st.inner_path = path.into();
        if path.is_empty() {
            return;
        }
        if let (Ok(t), Some(d)) = (shellmenu::get_ui_object::<IDropTarget>(self.hwnd, &[path.to_string()]), st.data.clone()) {
            let mut e = allowed;
            if unsafe { t.DragEnter(&d, keys, *pt_, &mut e) }.is_ok() {
                st.inner = Some(t);
            }
        }
    }
    fn reset(&self) {
        *self.st.borrow_mut() = Dentro::default();
        set_drop_feedback(&spot());
    }
}
impl IDropTarget_Impl for DropTarget_Impl {
    fn DragEnter(&self, d: Option<&IDataObject>, keys: MODIFIERKEYS_FLAGS, pt_: &POINTL, eff: *mut DROPEFFECT) -> Result<()> {
        let Some(d) = d else { return Ok(()) };
        {
            let mut st = self.st.borrow_mut();
            st.data = Some(d.clone());
            st.paths = paths_of(d);
            st.inner_path.clear();
        }
        if let Some(h) = &self.helper {
            let p = POINT { x: pt_.x, y: pt_.y };
            unsafe {
                let _ = h.DragEnter(self.hwnd, d, &p, *eff);
            }
        }
        self.DragOver(keys, pt_, eff)
    }
    fn DragOver(&self, keys: MODIFIERKEYS_FLAGS, pt_: &POINTL, eff: *mut DROPEFFECT) -> Result<()> {
        unsafe {
            let allowed = *eff;
            let mut sp = self.spot_at(pt_);
            let over_folder = sp.kind == SpotKind::Folder && (sp.item >= 0 || sp.row >= 0) && !sp.path.is_empty() && !sp.programa; // programa: não abre como pasta
            let mut spring: Option<String> = None;
            {
                let mut st = self.st.borrow_mut();
                if !over_folder {
                    st.spring_path.clear();
                } else if sp.path != st.spring_path {
                    st.spring_path = sp.path.clone();
                    st.spring_since = GetTickCount();
                } else if GetTickCount().wrapping_sub(st.spring_since) > 900 {
                    spring = Some(std::mem::take(&mut st.spring_path));
                }
            }
            if let Some(path) = spring {
                for _ in 0..2 {
                    // pisca duas vezes, como no Mac
                    set_drop_feedback(&spot());
                    let _ = RedrawWindow(self.hwnd, None, None, RDW_INVALIDATE | RDW_UPDATENOW);
                    std::thread::sleep(std::time::Duration::from_millis(70));
                    set_drop_feedback(&sp);
                    let _ = RedrawWindow(self.hwnd, None, None, RDW_INVALIDATE | RDW_UPDATENOW);
                    std::thread::sleep(std::time::Duration::from_millis(70));
                }
                self.switch_to("", keys, pt_, allowed); // o alvo antigo some junto com a pasta de antes
                spring_load(&path);
                sp = self.spot_at(pt_);
            }
            if sp.programa {
                // issue #208: programa (.exe, .bat, .cmd...): não existe alvo de soltar do Windows para o arquivo (o de
                // .bat/.cmd não existe mesmo): quem aceita os arquivos é o Finder, então o alvo interno sai de cena
                self.switch_to("", keys, pt_, allowed);
                // soltar num programa não copia nem move nada: o efeito é o de "copiar" (o original fica onde está)
                let cop = DROPEFFECT_COPY.0;
                *eff = DROPEFFECT(if allowed.0 & cop != 0 || allowed.0 == 0 {
                    cop
                } else {
                    allowed.0 & (cop | DROPEFFECT_LINK.0)
                });
            } else if sp.kind == SpotKind::Folder && mtp_alvo(&sp.path).is_some() {
                // pasta do telefone: não existe alvo de soltar do Windows (nada vive no disco); quem copia é o
                // WPD, na thread do Drop, então aqui só se mostra o "copiar"
                self.switch_to("", keys, pt_, allowed);
                *eff = DROPEFFECT_COPY;
            } else {
                self.switch_to(if sp.kind == SpotKind::Folder { &sp.path } else { "" }, keys, pt_, allowed);
                let inner = self.st.borrow().inner.clone();
                match (&sp.kind, inner) {
                    (SpotKind::Folder, Some(i)) => {
                        let _ = i.DragOver(keys, *pt_, eff);
                    }
                    _ => *eff = DROPEFFECT(self.custom_effect(&sp).0 & allowed.0),
                }
            }
            if let Some(h) = &self.helper {
                let p = POINT { x: pt_.x, y: pt_.y };
                let _ = h.DragOver(&p, *eff);
            }
        }
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        unsafe {
            if let Some(h) = &self.helper {
                let _ = h.DragLeave();
            }
            if let Some(i) = self.st.borrow().inner.clone() {
                let _ = i.DragLeave();
            }
        }
        self.reset();
        Ok(())
    }
    fn Drop(&self, d: Option<&IDataObject>, keys: MODIFIERKEYS_FLAGS, pt_: &POINTL, eff: *mut DROPEFFECT) -> Result<()> {
        unsafe {
            if let (Some(h), Some(d)) = (&self.helper, d) {
                let p = POINT { x: pt_.x, y: pt_.y };
                let _ = h.Drop(d, &p, *eff);
            }
            let sp = self.spot_at(pt_);
            if sp.kind == SpotKind::Folder && sp.programa {
                // issue #208: abre o programa com os caminhos soltos como argumentos (todos, com aspas), como o
                // Explorador; antes o soltar caía no alvo do Windows, que não existe para .bat/.cmd, e nada acontecia
                let mut paths = self.st.borrow().paths.clone();
                if paths.is_empty() {
                    if let Some(d) = d {
                        paths = paths_of(d);
                    }
                }
                run_program(&sp.path, &paths);
                *eff = DROPEFFECT_COPY;
            } else if sp.kind == SpotKind::Folder && mtp_alvo(&sp.path).is_some() {
                // soltar sobre uma pasta do telefone: o envio sai numa thread e o arrasto termina na hora como
                // "copiar" (o original fica onde está); o fim do envio chega pelo timer T_RELOAD
                let mut paths = self.st.borrow().paths.clone();
                if paths.is_empty() {
                    if let Some(d) = d {
                        paths = paths_of(d);
                    }
                }
                enviar_para_aparelho(&sp.path, &paths, self.hwnd);
                *eff = DROPEFFECT_COPY;
            } else if sp.kind == SpotKind::Folder {
                self.switch_to(&sp.path, keys, pt_, *eff);
                let inner = self.st.borrow_mut().inner.take();
                match (inner, d) {
                    (Some(i), Some(d)) => {
                        let _ = i.Drop(d, keys, *pt_, eff);
                    }
                    _ => *eff = DROPEFFECT_NONE,
                }
            } else {
                let e = DROPEFFECT(self.custom_effect(&sp).0 & (*eff).0);
                if e.0 != 0 {
                    let paths = self.st.borrow().paths.clone();
                    drop_custom(&sp, &paths);
                    *eff = e; // "atalho": quem arrastou não apaga o original
                } else {
                    *eff = DROPEFFECT_NONE;
                }
            }
        }
        self.reset();
        Ok(())
    }
}

/// Colar = soltar o conteúdo da área de transferência na pasta, com o efeito pedido por quem copiou.
pub fn paste_into(h: HWND, folder: &str) -> HRESULT {
    unsafe {
        let d = match OleGetClipboard() {
            Ok(d) => d,
            Err(e) => return e.code(),
        };
        let mut eff = DROPEFFECT_COPY;
        let fmt = RegisterClipboardFormatW(w!("Preferred DropEffect"));
        let fe = FORMATETC { cfFormat: fmt as u16, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
        if let Ok(mut m) = d.GetData(&fe) {
            let p = GlobalLock(m.u.hGlobal) as *const u32;
            if !p.is_null() {
                eff = DROPEFFECT(*p);
                let _ = GlobalUnlock(m.u.hGlobal);
            }
            ReleaseStgMedium(&mut m);
        }
        eff = if eff.0 & DROPEFFECT_MOVE.0 != 0 { DROPEFFECT_MOVE } else { DROPEFFECT_COPY };
        let t: IDropTarget = match shellmenu::get_ui_object(h, &[folder.to_string()]) {
            Ok(t) => t,
            Err(e) => return e.code(),
        };
        let p0 = POINTL { x: 0, y: 0 };
        let mut e = eff;
        let keys = MODIFIERKEYS_FLAGS(1);
        if t.DragEnter(&d, keys, p0, &mut e).is_ok() && e != DROPEFFECT_NONE {
            e = eff;
            match t.Drop(&d, keys, p0, &mut e) {
                Ok(()) => S_OK,
                Err(x) => x.code(),
            }
        } else {
            let _ = t.DragLeave();
            E_FAIL
        }
    }
}

// ---- arrastar para fora
fn attach_drag_image(d: &IDataObject, path: &str) {
    unsafe {
        let Ok(helper) = CoCreateInstance::<_, IDragSourceHelper>(&CLSID_DragDropHelper, None, CLSCTX_INPROC_SERVER) else { return };
        let px = (icon() * s().scale) as i32;
        let w = wz(path);
        let Ok(f) = SHCreateItemFromParsingName::<_, _, IShellItemImageFactory>(pc(&w), None) else { return };
        let Ok(hb) = f.GetImage(SIZE { cx: px, cy: px }, SIIGBF_RESIZETOFIT) else { return };
        let mut bm = BITMAP::default();
        GetObjectW(hb, std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _));
        let di = SHDRAGIMAGE { sizeDragImage: SIZE { cx: bm.bmWidth, cy: bm.bmHeight.abs() }, ptOffset: POINT { x: bm.bmWidth / 2, y: bm.bmHeight.abs() / 2 }, hbmpDragImage: hb, crColorKey: COLORREF(0xFFFFFFFF) };
        if helper.InitializeFromBitmap(&di, d).is_err() {
            let _ = DeleteObject(hb); // o helper passa a ser dono do bitmap só se aceitar
        }
    }
}
pub fn start_drag_out() {
    let paths = selected_paths();
    if paths.is_empty() {
        return;
    }
    let Ok(d) = shellmenu::get_ui_object::<IDataObject>(s().hwnd, &paths) else { return };
    unsafe {
        let _ = ReleaseCapture();
        s().drag = Drag::None;
        attach_drag_image(&d, &paths[0]);
        s().own_drag = true;
        let _ = SHDoDragDrop(s().hwnd, &d, None, DROPEFFECT_COPY | DROPEFFECT_MOVE | DROPEFFECT_LINK);
        s().own_drag = false;
    }
    set_drop_feedback(&spot());
}
