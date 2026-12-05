//! Varre um modulo PE no disco com a mesma assinatura do gancho das abas (janelas/src/mj4.rs) e mostra a vaga
//! encontrada. Serve para provar, fora do Chrome, que a varredura por assinatura casa com o chrome.dll instalado.
//! Uso: abas_scan.exe <arquivo pe>

use std::fs;

const SIG: [u8; 16] = [0x48, 0x89, 0xd0, 0x0f, 0x57, 0xc0, 0x0f, 0x11, 0x42, 0x20, 0x0f, 0x11, 0x42, 0x10, 0x0f, 0x10];
const SIG8: u64 = 0x110f_c057_0fd0_8948;
const VAGA: usize = 123;
const TAM: usize = 144;

#[derive(Clone, Copy)]
struct Secao {
    nome: [u8; 8],
    va: u32,
    vsize: u32,
    raw: u32,
    rawsize: u32,
}

fn le_u16(d: &[u8], p: usize) -> u16 {
    u16::from_le_bytes([d[p], d[p + 1]])
}
fn le_u32(d: &[u8], p: usize) -> u32 {
    u32::from_le_bytes([d[p], d[p + 1], d[p + 2], d[p + 3]])
}
fn le_u64(d: &[u8], p: usize) -> u64 {
    u64::from_le_bytes([d[p], d[p + 1], d[p + 2], d[p + 3], d[p + 4], d[p + 5], d[p + 6], d[p + 7]])
}
fn le_usize(d: &[u8], p: usize, w: usize) -> u64 {
    if w == 8 {
        le_u64(d, p)
    } else {
        le_u32(d, p) as u64
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("uso: abas_scan.exe <arquivo pe>");
        std::process::exit(2);
    }
    let caminho = &args[1];
    let d = match fs::read(caminho) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("erro ao ler {caminho}: {e}");
            std::process::exit(1);
        }
    };
    println!("arquivo: {caminho} ({} bytes)", d.len());
    if d.len() < 0x200 {
        println!("RESULTADO: arquivo pequeno demais para PE");
        return;
    }
    let e_lfanew = le_u32(&d, 0x3C) as usize;
    if e_lfanew < 0x40 || e_lfanew + 24 > d.len() {
        println!("RESULTADO: nao e PE (e_lfanew={e_lfanew:#x})");
        return;
    }
    let nt = e_lfanew;
    let nsec = le_u16(&d, nt + 6) as usize;
    let opt_size = le_u16(&d, nt + 20) as usize;
    let magic = le_u16(&d, nt + 24);
    let pe32mais = magic == 0x20b;
    let w: usize = if pe32mais { 8 } else { 4 };
    let imagem = le_u32(&d, nt + 24 + 56) as u64;
    let image_base: u64 = if pe32mais { le_u64(&d, nt + 24 + 24) } else { le_u32(&d, nt + 24 + 28) as u64 };
    println!("magic={magic:#x} secoes={nsec} SizeOfImage={imagem:#x} ImageBase={image_base:#x}");
    let tab = nt + 24 + opt_size;
    let mut secoes: Vec<Secao> = Vec::new();
    for k in 0..nsec.min(96) {
        let s = tab + k * 40;
        if s + 40 > d.len() {
            break;
        }
        let mut nome = [0u8; 8];
        nome.copy_from_slice(&d[s..s + 8]);
        secoes.push(Secao {
            nome,
            vsize: le_u32(&d, s + 8),
            va: le_u32(&d, s + 12),
            rawsize: le_u32(&d, s + 16),
            raw: le_u32(&d, s + 20),
        });
    }
    let mut texto: Option<Secao> = None;
    let mut dados: Vec<Secao> = Vec::new();
    for s in &secoes {
        let n = &s.nome;
        if n.starts_with(b".text") && n[5] == 0 {
            texto = Some(*s);
        } else if dados.len() < 8 && ((n.starts_with(b".rdata") && n[6] == 0) || (n.starts_with(b".data") && n[5] == 0)) {
            dados.push(*s);
        }
    }
    let Some(t) = texto else {
        println!("RESULTADO: sem secao .text");
        return;
    };
    println!(".text va={:#x} vsize={:#x} raw={:#x} rawsize={:#x}", t.va, t.vsize, t.raw, t.rawsize);
    let ini = t.raw as usize;
    let mut fim = ini + t.vsize as usize;
    if fim > d.len() {
        fim = d.len();
    }
    if fim <= ini + 16 {
        println!("RESULTADO: .text fora do arquivo");
        return;
    }
    let corpo = &d[ini..fim];
    let mut achados: Vec<usize> = Vec::new();
    let mut p = 0usize;
    while p + 16 <= corpo.len() {
        if le_u64(corpo, p) == SIG8 && corpo[p..p + 16] == SIG {
            achados.push(p);
            if achados.len() > 8 {
                break;
            }
        }
        p += 1;
    }
    println!("assinatura no .text: {} ocorrencia(s)", achados.len());
    for a in &achados {
        println!("  RVA {:#x}", t.va as usize + a);
    }
    if achados.len() != 1 {
        println!("RESULTADO: FAIL (a assinatura tem de aparecer uma vez so)");
        return;
    }
    let alvo = image_base + (t.va as u64 + achados[0] as u64);
    let text_faixa = (t.va as u64, t.vsize as u64);
    let mut bons = 0;
    let mut total_ptr = 0;
    for s in &dados {
        let ini_d = s.raw as usize;
        let fim_d = (ini_d + s.vsize as usize).min(d.len());
        if fim_d < ini_d + 8 {
            continue;
        }
        let mut q = ini_d;
        while q + 8 <= fim_d {
            if le_usize(&d, q, w) == alvo {
                total_ptr += 1;
                let rva = s.va as usize + (q - ini_d);
                let mut tras = 0usize;
                while tras < 512 {
                    let passo = (tras + 1) * 8;
                    if rva < passo || q < passo {
                        break;
                    }
                    let v = le_usize(&d, q - passo, w);
                    if v < image_base {
                        break;
                    }
                    let r = v - image_base;
                    if r < text_faixa.0 || r >= text_faixa.0 + text_faixa.1 {
                        break;
                    }
                    tras += 1;
                }
                let mut adiante = 0usize;
                while adiante < 512 {
                    let depois = rva + (adiante + 1) * 8;
                    let qq = q + (adiante + 1) * 8;
                    if depois as u64 >= imagem || qq + 8 > d.len() {
                        break;
                    }
                    let v = le_usize(&d, qq, w);
                    if v < image_base {
                        break;
                    }
                    let r = v - image_base;
                    if r < text_faixa.0 || r >= text_faixa.0 + text_faixa.1 {
                        break;
                    }
                    adiante += 1;
                }
                let ok = tras == VAGA && tras + adiante + 1 == TAM;
                println!("  ponteiro em .{} RVA {:#x}: tras={} adiante={} total={} vaga_ok={}", trim(&s.nome), rva, tras, adiante, tras + adiante + 1, ok);
                if ok {
                    bons += 1;
                }
            }
            q += 8;
        }
    }
    println!("ponteiros para a assinatura: {total_ptr}, vacas validas: {bons}");
    if bons == 1 {
        println!("RESULTADO: OK (vaga unica de {TAM} entradas, slot {VAGA})");
    } else {
        println!("RESULTADO: FAIL (vacas validas = {bons})");
    }
}

fn trim(n: &[u8; 8]) -> String {
    let mut s = String::new();
    for c in n.iter() {
        if *c == 0 {
            break;
        }
        s.push(*c as char);
    }
    s
}