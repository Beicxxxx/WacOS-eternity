// macjanela.cpp, parte 4: a foto da faixa de cima do app (barra própria) e a medida dela (botões do app, grupo movido,
// ˅ do Chrome, recusa), e o gancho das abas do Chrome.

/// foto só do que o app desenha (para medir a barra), sem a nossa faixa filha: o Chromium desenha tudo numa filha do
/// processo da GPU ("Intermediate D3D Window"); a foto é dela, posta no lugar dela dentro da janela
pub fn foto_do_app(i: &mut Info, mdc: HDC, wr: &RECT, ww: i32, hh: i32) -> bool {
    let h = i.owner;
    unsafe {
        if i.filho {
            struct B {
                achou: HWND,
                area: i32,
            }
            unsafe extern "system" fn cb(c: HWND, l: LPARAM) -> BOOL {
                // pânico aqui não pode derrubar o programa onde a DLL está (vira o valor neutro)
                crate::guarda(FALSE, || {
                    let b = &mut *(l.0 as *mut B);
                    if !IsWindowVisible(c).as_bool() || class_name(c) != "Intermediate D3D Window" {
                        return TRUE;
                    }
                    let r = win_rect(c);
                    let a = (r.right - r.left) * (r.bottom - r.top);
                    if a > b.area {
                        b.area = a;
                        b.achou = c;
                    }
                    TRUE
                })
            }
            let mut b = B { achou: HWND::default(), area: 0 };
            let _ = EnumChildWindows(h, Some(cb), LPARAM(&mut b as *mut _ as isize));
            // a janela de desenho é de OUTRO processo (o da GPU): o PrintWindow espera por ele. Travado, a foto travaria a
            // janela do app junto; antes, confere se ele responde (100 ms)
            if !b.achou.0.is_null() {
                let mut rr_ = 0usize;
                if IsHungAppWindow(b.achou).as_bool() || SendMessageTimeoutW(b.achou, WM_NULL, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG | SMTO_BLOCK, 100, Some(&mut rr_)).0 == 0 {
                    return false;
                }
                let cr = win_rect(b.achou);
                let (cw, ch) = (cr.right - cr.left, (cr.bottom - cr.top).min(hh + 8));
                let d2 = CreateCompatibleDC(mdc);
                let b2 = CreateCompatibleBitmap(mdc, cw.max(1), ch.max(1)); // só a faixa de cima
                let o2 = SelectObject(d2, b2);
                let ok = PrintWindow(b.achou, d2, PRINT_WINDOW_FLAGS(2)).as_bool(); // PW_RENDERFULLCONTENT
                if ok {
                    let all = RECT { left: 0, top: 0, right: ww, bottom: hh };
                    FillRect(mdc, &all, HBRUSH(GetStockObject(BLACK_BRUSH).0));
                    let _ = BitBlt(mdc, cr.left - wr.left, cr.top - wr.top, cw, ch, d2, 0, 0, SRCCOPY);
                }
                SelectObject(d2, o2);
                let _ = DeleteObject(b2);
                let _ = DeleteDC(d2);
                if ok {
                    return true;
                }
            }
        }
        // sem a janela de desenho do Chromium: a foto da janela inteira traria a nossa faixa filha; some durante a foto
        let esconde = i.filho && visible(i.overlay);
        if esconde {
            let _ = SetWindowPos(i.overlay, None, 0, 0, 0, 0, SWP_HIDEWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW);
        }
        let ok = PrintWindow(h, mdc, PRINT_WINDOW_FLAGS(2)).as_bool();
        if esconde {
            let _ = SetWindowPos(i.overlay, None, 0, 0, 0, 0, SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        ok
    }
}
fn dist3(a: u32, b: u32) -> i32 {
    ((a & 255) as i32 - (b & 255) as i32).abs() + (((a >> 8) & 255) as i32 - ((b >> 8) & 255) as i32).abs() + (((a >> 16) & 255) as i32 - ((b >> 16) & 255) as i32).abs()
}
pub fn medir_barra(i: &mut Info) {
    let h = i.owner;
    if !visible(h) || iconic(h) || fullscreen(h) || i.moving || i.transit {
        return;
    }
    let wr = win_rect(h);
    let f = frame_rect(h);
    let sc = scale(h);
    let bh = if i.bar_h != 0 { i.bar_h } else { (32.0 * sc) as i32 };
    // a foto vai 24 pt abaixo da barra: o pé de um ícone que atravessa a barra
    let ww = wr.right - wr.left;
    let hb = (f.top - wr.top) + bh;
    let hh = (hb + (24.0 * sc) as i32).min(wr.bottom - wr.top);
    if !(200..=16384).contains(&ww) || hb < 16 || hh > 1024 {
        return;
    }
    let mut done = false;
    unsafe {
        let mdc = CreateCompatibleDC(None);
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: ww, biHeight: -hh, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let Ok(bmp) = CreateDIBSection(mdc, &bi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(mdc);
            return;
        };
        let old = SelectObject(mdc, bmp);
        let ok = foto_do_app(i, mdc, &wr, ww, hh);
        let _ = GdiFlush();
        let px: Vec<u32> = std::slice::from_raw_parts(bits as *const u32, (ww * hh) as usize).to_vec();
        SelectObject(mdc, old);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mdc);
        let at = |x: i32, y: i32| px[(y * ww + x) as usize] & 0xFFFFFF;
        let (x0, x1, y0) = ((f.left - wr.left).max(0), ww.min(f.right - wr.left), f.top - wr.top);
        let ya = y0 + (3.0 * sc) as i32;
        let yb = hb.min(y0 + bh - (3.0 * sc) as i32);
        if ok && yb > ya && x1 - x0 > 200 {
            // fundo da barra: a cor mais comum
            let mut cnt: Vec<(u32, i32)> = Vec::new();
            let mut y = ya;
            while y < yb {
                let mut x = x0;
                while x < x1 {
                    let v = at(x, y);
                    match cnt.iter_mut().find(|p| p.0 == v) {
                        Some(p) => p.1 += 1,
                        None => {
                            if cnt.len() < 256 {
                                cnt.push((v, 1));
                            }
                        }
                    }
                    x += 4;
                }
                y += 3;
            }
            let mut bg = 0u32;
            let mut best = 0;
            for c in &cnt {
                if c.1 > best {
                    best = c.1;
                    bg = c.0;
                }
            }
            // tudo preto: o app ainda não desenhou (o Discord escuro tem a barra preto puro: só o fundo não basta)
            let mut drawn = bg != 0;
            let mut y = ya;
            while y < yb && !drawn {
                let mut x = x0;
                while x < x1 && !drawn {
                    drawn = at(x, y) != 0;
                    x += 3;
                }
                y += 2;
            }
            if drawn {
                done = true;
                medir_desenho(i, &px, ww, hh, &at, bg, x0, x1, y0, ya, yb, hb, bh, sc);
            }
        }
    }
    if done {
        i.layout_at = if i.remedir { 0 } else { tick() | 1 };
    }
    i.remedir = false;
}
#[allow(clippy::too_many_arguments)]
fn medir_desenho(i: &mut Info, px: &[u32], ww: i32, hh: i32, at: &dyn Fn(i32, i32) -> u32, bg: u32, x0: i32, x1: i32, y0: i32, ya: i32, yb: i32, _hb: i32, bh: i32, sc: f32) {
    let h = i.owner;
    // os três botões do app: os três grupos de colunas com desenho mais à direita (×, □ e —), com o mesmo passo; a
    // faixa vai até meio passo antes do centro do "—"
    let mut gr: Vec<(i32, i32)> = Vec::new(); // [começo, fim] de cada grupo, da direita para a esquerda
    let (mut ink, mut end) = (false, 0);
    let lim = x0.max(x1 - (240.0 * sc) as i32);
    // só nos 30 pt de cima: com a barra medida alta demais entrava o traço que separa a barra do conteúdo
    let yg = yb.min(y0 + (30.0 * sc) as i32);
    let mut x = x1 - 2;
    while x >= lim {
        let any = (ya..yg).any(|y| dist3(at(x, y), bg) > 40);
        if any && !ink {
            ink = true;
            end = x;
        } else if !any && ink {
            ink = false;
            gr.push((x + 1, end));
            if gr.len() == 4 {
                break;
            }
        }
        x -= 1;
    }
    let mut pr = 0.0f32;
    if gr.len() >= 3 {
        let c = |k: usize| (gr[k].0 + gr[k].1) as f32 / 2.0;
        let (c0, c1, c2) = (c(0), c(1), c(2));
        let (p1, p2) = (c0 - c1, c1 - c2);
        if (p1 - p2).abs() <= 4.0 * sc && p1 >= 24.0 * sc && p1 <= 64.0 * sc {
            pr = ((x1 as f32 - c2) + p1 / 2.0) / sc + 2.0;
            // um traço fino logo antes dos botões (o separador do Discord antes do —): a faixa cobre ele também
            if gr.len() == 4 && gr[3].1 - gr[3].0 <= (2.0 * sc) as i32 && gr[2].0 - gr[3].1 <= (24.0 * sc) as i32 {
                pr = pr.max((x1 - gr[3].0) as f32 / sc + 4.0);
            }
            // a altura pelos botões do app (o centro do desenho deles), quando a medida pela cor não acertou
            let (mut ymin, mut ymax) = (i32::MAX, -1);
            for xx in gr[2].0..=gr[0].1 {
                for y in ya..yg {
                    if dist3(at(xx, y), bg) > 40 {
                        ymin = ymin.min(y);
                        ymax = ymax.max(y);
                    }
                }
            }
            if ymax >= 0 {
                let cc = (ymin + ymax) / 2 - y0;
                let want = ((20.0 * sc) as i32).max(2 * cc + 1);
                let rf_ = if i.bar_cor != 0 { i.bar_cor } else { i.bar_h };
                let nb = if rf_ >= (48.0 * sc) as i32 || (rf_ / 2 - cc).abs() > (4.0 * sc) as i32 { want } else { 0 };
                if nb != i.bar_glyph {
                    i.bar_glyph = nb;
                    if nb != 0 {
                        i.bar_h = nb;
                    }
                    place_overlay(i);
                }
            }
        }
    }
    if pr > 0.0 && (pr - i.patch_r).abs() >= 1.0 {
        i.patch_r = pr;
        *G_ULTIMO_PATCH.get() = pr;
        place_overlay(i);
    }
    // (3) sem o gancho (a barra é a página do app): o grupo de ícones que começa debaixo dos botões do Mac e termina num
    // vão de 24 pt anda para depois deles, se lá estiver vazio
    let (old_w, old_dst, old_src) = (i.chunk_w, i.chunk_dst, i.chunk_src);
    let old_seta = [i.seta_x, i.seta_y, i.seta_w, i.seta_h];
    let old_gr = [i.gr_w, i.gr_src];
    i.gr_w = 0;
    i.chunk_w = 0;
    // sem os três botões do app medidos, a faixa da direita cobriria uma largura chutada: também recusa
    let mut recusa = i.patch_r <= 0.0;
    let mut porque: i32 = if recusa { 1 } else { 0 }; // 1 botões do app não medidos, 2 desenho do app debaixo dos botões do Mac
    if G_LP_SLOT.load(Ordering::SeqCst) != 0 {
        medir_seta(i, at, &dist3, bg, x0, x1, y0, ya, yb, sc);
    } else {
        // só numa faixa de ±10 pt em volta do centro dos botões
        let cy = y0 + (lights_y(i, bh as f32 / sc) * sc) as i32;
        let (ba, bb) = (ya.max(cy - (10.0 * sc) as i32), yb.min(cy + (10.0 * sc) as i32));
        let ink = |x: i32| (ba..bb).any(|y| dist3(at(x, y), bg) > 40);
        let lights = (patch_l(i) * sc) as i32;
        let s0 = (x0 + 1..x1.min(x0 + lights)).find(|&x| ink(x)).unwrap_or(-1);
        if s0 >= 0 {
            let need = (24.0 * sc) as i32;
            let (mut e0, mut gap) = (s0, 0);
            let mut x = s0;
            while x < x1.min(x0 + (220.0 * sc) as i32) {
                if ink(x) {
                    e0 = x;
                    gap = 0;
                } else {
                    gap += 1;
                    if gap >= need {
                        break;
                    }
                }
                x += 1;
            }
            let cw = e0 - s0 + 1 + (4.0 * sc) as i32; // com uma folga em volta
            // como no Mac (medido no Chrome do Mac): o 1º item da barra ~16 pt depois do verde
            let (lx0, lp, lr) = lights_layout(i);
            let src = x0.max(s0 - (2.0 * sc) as i32);
            let dst = x0 + ((lx0 + 2.0 * lp + lr + 16.0) * sc) as i32 - (s0 - src);
            // vazio só precisa estar o que fica além do fim do grupo
            let mut livre = gap >= need && dst + cw + need / 2 < x1;
            let mut xx = dst.max(e0 + 1);
            while livre && xx < dst + cw + need / 2 {
                if ink(xx) {
                    livre = false;
                }
                xx += 1;
            }
            // a altura de verdade do grupo dentro da barra; e ele tem de acabar dentro da barra (o sino do TeamSpeak)
            let (mut gt, mut gb) = (i32::MAX, -1);
            for yy in ya..=yb.min(hh - 1) {
                if (s0..=e0).any(|xx| dist3(at(xx, yy), bg) > 40) {
                    gt = gt.min(yy);
                    gb = yy;
                }
            }
            if gb < 0 || gb >= yb {
                livre = false;
            }
            let (ta, tb) = ((y0 + 1).max(gt - (2.0 * sc) as i32), (y0 + bh).min(gb + 1 + (2.0 * sc) as i32));
            if livre && tb - ta > 0 {
                i.chunk_w = cw;
                i.chunk_h = tb - ta;
                i.chunk_src = src - x0;
                i.chunk_dst = dst - x0;
                i.chunk_top = ta - y0;
            }
        }
        // (4) a faixa NUNCA come o app: se embaixo dos botões do Mac sobra desenho do app que não andou, a janela fica com
        // a barra do próprio app (recusa). Linhas quase inteiras de desenho são traços e não contam.
        let pl = x1.min(x0 + lights);
        let sw = pl - (x0 + 2);
        let (mut px1, mut py1, mut sobra) = (0, 0, false);
        let mut y = ya;
        while y < yb && !sobra && sw > 0 {
            let (mut n, mut fora) = (0, 0);
            for x in x0 + 2..pl {
                if dist3(at(x, y), bg) > 40 {
                    n += 1;
                    let fora_do_grupo = i.chunk_w == 0 || x < x0 + i.chunk_src || x >= x0 + i.chunk_src + i.chunk_w || y < y0 + i.chunk_top || y >= y0 + i.chunk_top + i.chunk_h;
                    if fora_do_grupo {
                        if fora == 0 {
                            px1 = x - x0;
                            py1 = y - y0;
                        }
                        fora += 1;
                    }
                }
            }
            if fora > 0 && n * 10 < sw * 8 {
                sobra = true;
            }
            y += 1;
        }
        // (5) o grupo do app logo antes dos botões do Windows vai para a borda direita (só com a faixa filha)
        if i.filho && i.patch_r > 0.0 {
            let pr0 = x1 - (i.patch_r * sc) as i32;
            let need = (24.0 * sc) as i32;
            let mut e1 = -1;
            let mut x = pr0 - 1;
            while x > (x0 + lights).max(pr0 - (80.0 * sc) as i32) {
                if ink(x) {
                    e1 = x;
                    break;
                }
                x -= 1;
            }
            if e1 >= 0 {
                let (mut s1, mut gap) = (e1, 0);
                let mut x = e1;
                while x > x0 + lights + (40.0 * sc) as i32 {
                    if ink(x) {
                        s1 = x;
                        gap = 0;
                    } else {
                        gap += 1;
                        if gap >= need {
                            break;
                        }
                    }
                    x -= 1;
                }
                // (e sem pegar o grupo da esquerda, numa janela estreita: sairia desenhado duas vezes)
                let mut ok = gap >= need && e1 - s1 < (200.0 * sc) as i32 && (i.chunk_w == 0 || s1 > x0 + i.chunk_src + i.chunk_w + need);
                let (mut gt, mut gb) = (i32::MAX, -1);
                if ok {
                    for yy in ya..=yb.min(hh - 1) {
                        if (s1..=e1).any(|xx| dist3(at(xx, yy), bg) > 40) {
                            gt = gt.min(yy);
                            gb = yy;
                        }
                    }
                }
                if gb < 0 || gb >= yb {
                    ok = false;
                }
                if ok {
                    let (ta, tb) = ((y0 + 1).max(gt - (2.0 * sc) as i32), (y0 + bh).min(gb + 1 + (2.0 * sc) as i32));
                    let src = s1 - (2.0 * sc) as i32;
                    i.gr_src = src - x0;
                    i.gr_w = e1 + (2.0 * sc) as i32 + 1 - src;
                    i.gr_top = ta - y0;
                    i.gr_h = tb - ta;
                }
            }
        }
        if sobra && !recusa {
            recusa = true;
            porque = 2 | px1.min(4095) << 4 | py1.min(4095) << 16 | if i.chunk_w != 0 { 1 << 30 } else { 0 }; // e onde
        }
    }
    let mut img_mudou = false;
    if i.filho {
        // as cópias do grupo e do ˅ para a faixa filha desenhar, sem o fundo: a cor da barra vira transparente e a borda
        // suave do ícone é separada dela (alfa pela distância até o fundo)
        let copia = |v: &mut Vec<u32>, sx: i32, sy: i32, cw: i32, chh: i32| -> bool {
            let mut n: Vec<u32> = Vec::new();
            if cw > 0 && chh > 0 {
                n = vec![0u32; (cw * chh) as usize];
                let pxa = |x: i32, y: i32| px[(y.clamp(0, hh - 1) * ww + x.clamp(0, ww - 1)) as usize] & 0xFFFFFF;
                // o fundo daqui: a cor mais comum na borda do recorte
                let mut bc: Vec<u32> = Vec::new();
                for y in 0..chh {
                    let passo = if y == 0 || y == chh - 1 { 1 } else { (cw - 1).max(1) };
                    let mut x = 0;
                    while x < cw {
                        bc.push(pxa(sx + x, sy + y));
                        x += passo;
                    }
                }
                let bgc = mais_comum(&bc).unwrap_or(bg);
                let (b_r, b_g, b_b) = (((bgc >> 16) & 255) as i32, ((bgc >> 8) & 255) as i32, (bgc & 255) as i32);
                for y in 0..chh {
                    for x in 0..cw {
                        let v = pxa(sx + x, sy + y);
                        let (r, g, b) = (((v >> 16) & 255) as i32, ((v >> 8) & 255) as i32, (v & 255) as i32);
                        let d = (r - b_r).abs().max((g - b_g).abs()).max((b - b_b).abs());
                        let a = (d * 255 / 48).clamp(0, 255); // 48 de diferença no canal mais distante: opaco
                        let un = |c: i32, f: i32| (c - (255 - a) * f / 255).clamp(0, a); // pré-multiplicado
                        n[(y * cw + x) as usize] = if a != 0 { (a as u32) << 24 | (un(r, b_r) as u32) << 16 | (un(g, b_g) as u32) << 8 | un(b, b_b) as u32 } else { 0 };
                    }
                }
            }
            if n != *v {
                *v = n;
                return true;
            }
            false
        };
        img_mudou |= copia(&mut i.img_grupo, x0 + i.chunk_src, y0 + i.chunk_top, i.chunk_w, i.chunk_h);
        img_mudou |= copia(&mut i.img_seta, x0 + i.seta_x, y0 + i.seta_y, i.seta_w, i.seta_h);
        img_mudou |= copia(&mut i.img_grupo_r, x0 + i.gr_src, y0 + i.gr_top, i.gr_w, i.gr_h);
    }
    if G_LP_SLOT.load(Ordering::SeqCst) != 0 {
        recusa = false; // Chrome com o gancho: o espaço é aberto pelo próprio Chrome
        porque = 0;
    }
    // (issue #497) trocar de aba, passar o mouse num ícone ou um quadro do app no meio do desenho mudava a medida por um
    // instante e a faixa sumia e voltava (os botões do Windows piscando no Discord e no Spotify). A mudança só vale
    // repetida numa segunda medida ~1,5 s depois; e uma janela que já trocou 4 vezes fica com a barra do app.
    if i.layout_at != 0 && recusa != i.recusa {
        if i.recusa_trocas >= 4 {
            recusa = true;
        } else if i.recusa_n == 0 {
            i.recusa_n = 1;
            recusa = i.recusa;
            i.remedir = true; // confere na próxima volta do timer
        } else {
            i.recusa_n = 0;
            i.recusa_trocas = i.recusa_trocas.saturating_add(1);
        }
    } else {
        i.recusa_n = 0;
    }
    if !recusa {
        porque = 0;
    } else if porque == 0 {
        porque = 1;
    }
    unsafe {
        let _ = SetPropW(h, w!("MacJanelaRecusa"), HANDLE(if recusa { porque as isize } else { 0 } as *mut _));
    }
    let mudou_recusa = recusa != i.recusa;
    i.recusa = recusa;
    if i.chunk_w != old_w || i.chunk_dst != old_dst || i.chunk_src != old_src || [i.seta_x, i.seta_y, i.seta_w, i.seta_h] != old_seta || mudou_recusa || img_mudou || [i.gr_w, i.gr_src] != old_gr {
        place_overlay(i);
    }
}
// ---- abas horizontais com espaço para os botões do Mac (Chrome), como o Chrome do Mac. O gancho troca o ponteiro do
// BrowserFrameViewWin::GetBrowserLayoutParams na tabela virtual da classe (sem reescrever instruções do app), chama a
// original e põe na "área reservada" do começo da linha a largura dos botões do Mac. Só para as versões medidas: o
// ponteiro na tabela tem de apontar exatamente para a função e os primeiros 16 bytes dela têm de bater.
struct GanchoChromium {
    dll: &'static str,
    vt: u32,
    slot: usize,
    func: u32,
    sig: [u8; 16],
}
const G_GANCHOS: [GanchoChromium; 2] = [
    // Chrome 157.0.8103.79 (chrome.dll.pdb 57DD8BAFFD89996F4C4C44205044422E1): vftable 0x100845a0, slot 123
    GanchoChromium { dll: "chrome.dll", vt: 0x100845a0, slot: 123, func: 0x371cb40, sig: [0x48, 0x89, 0xd0, 0x0f, 0x57, 0xc0, 0x0f, 0x11, 0x42, 0x20, 0x0f, 0x11, 0x42, 0x10, 0x0f, 0x10] },
    // Chrome 158.0.8127.37, medido sem o .pdb (27/11/2026): a única função do chrome.dll com os 16 bytes da 157 está em
    // 0x3706430 e o único ponteiro para ela fica numa tabela de 144 entradas que começa em 0x103506d8, no slot 123 (o
    // mesmo da 157)
    GanchoChromium { dll: "chrome.dll", vt: 0x103506d8, slot: 123, func: 0x3706430, sig: [0x48, 0x89, 0xd0, 0x0f, 0x57, 0xc0, 0x0f, 0x11, 0x42, 0x20, 0x0f, 0x11, 0x42, 0x10, 0x0f, 0x10] },
];
/// os primeiros 16 bytes de BrowserFrameViewWin::GetBrowserLayoutParams, iguais nas versões medidas (157 e 158)
const SIG_ABAS: [u8; 16] = [0x48, 0x89, 0xd0, 0x0f, 0x57, 0xc0, 0x0f, 0x11, 0x42, 0x20, 0x0f, 0x11, 0x42, 0x10, 0x0f, 0x10];
/// os mesmos 8 primeiros bytes como u64 (little-endian): o .text do Electron passa de 200 MB e comparar 8 bytes antes
/// de olhar os 16 é o que mantém a varredura rápida
const SIG_ABAS_8: u64 = 0x110f_c057_0fd0_8948;
/// a vaga que o Chrome usa na tabela virtual e o tamanho dela (157 e 158: a 123 de 144)
const VAGA_ABAS: usize = 123;
const TAM_TABELA_ABAS: usize = 144;
/// já varridos nesta sessão (endereço base do módulo): a varredura é pesada e não se repete por janela nova, mas
/// também não pode ser única para a sessão inteira. O Electron traz o Chromium dentro do próprio .exe e a assinatura
/// do Chrome não existe lá; com uma trava só de sessão, um app Electron aberto antes deixaria o Chrome sem os botões
/// do Mac até reiniciar o programa.
const MAX_VARRIDOS: usize = 8;
static G_VARRIDOS: [AtomicIsize; MAX_VARRIDOS] = [
    AtomicIsize::new(0),
    AtomicIsize::new(0),
    AtomicIsize::new(0),
    AtomicIsize::new(0),
    AtomicIsize::new(0),
    AtomicIsize::new(0),
    AtomicIsize::new(0),
    AtomicIsize::new(0),
];
/// a vaga encontrada pela assinatura fica guardada: o Chrome abre várias janelas e a varredura acontece uma vez só
static G_ABAS_SLOT: AtomicIsize = AtomicIsize::new(0);
static G_ABAS_FUNC: AtomicIsize = AtomicIsize::new(0);
#[cfg(target_arch = "x86_64")]
type LayoutParamsFn = unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> *mut core::ffi::c_void;
#[cfg(target_arch = "x86")]
type LayoutParamsFn = unsafe extern "fastcall" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> *mut core::ffi::c_void;
static G_LP_ORIG: AtomicIsize = AtomicIsize::new(0);
/// BrowserLayoutParams: gfx::Rect visual_client_area (0x00), leading_exclusion { SizeF content; float hpad, vpad } (0x10),
/// trailing_exclusion (0x20). Em floats: [4] largura e [5] altura do começo, [9] altura do fim.
unsafe fn layout_params_corpo(self_: *mut core::ffi::c_void, out: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    let orig: LayoutParamsFn = std::mem::transmute(G_LP_ORIG.load(Ordering::SeqCst));
    let r = orig(self_, out);
    let need = lead_w_get();
    if !out.is_null() && need > 0.0 {
        let p = out as *mut f32;
        if *p.add(4) < need {
            *p.add(4) = need;
            if *p.add(5) < *p.add(9) {
                *p.add(5) = *p.add(9);
            }
            if *p.add(5) <= 0.0 {
                *p.add(5) = 30.0;
            }
        }
    }
    r
}
#[cfg(target_arch = "x86_64")]
unsafe extern "system" fn layout_params_hook(self_: *mut core::ffi::c_void, out: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    layout_params_corpo(self_, out)
}
#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn layout_params_hook(self_: *mut core::ffi::c_void, out: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    layout_params_corpo(self_, out)
}
/// lê um inteiro do módulo sem exigir alinhamento
unsafe fn le_u16(p: *const u8) -> u16 {
    std::ptr::read_unaligned(p as *const u16)
}
unsafe fn le_u32(p: *const u8) -> u32 {
    std::ptr::read_unaligned(p as *const u32)
}
unsafe fn le_usize(p: *const u8) -> usize {
    std::ptr::read_unaligned(p as *const usize)
}
unsafe fn le_u64(p: *const u8) -> u64 {
    std::ptr::read_unaligned(p as *const u64)
}
/// o ponteiro guardado em p aponta para dentro de (va, va+tam) do módulo?
unsafe fn aponta_no_texto(base: *mut u8, text: (usize, usize), p: *const u8) -> bool {
    let v = le_usize(p);
    let b = base as usize;
    if v < b {
        return false;
    }
    let r = v - b;
    r >= text.0 && r < text.0 + text.1
}
/// Acha a vaga das abas pela assinatura, sem tabela de versões. A assinatura tem de aparecer UMA vez no .text e o único
/// ponteiro para ela tem de estar na vaga 123 (122 ponteiros de código antes, o resto da tabela de 144 depois). É o que
/// separa o Chrome dos builds nunca medidos: em 02/12 a busca só pela assinatura casava com Brave, Chrome Beta e Helium,
/// e no Chromium 156 caía na vaga 124.
unsafe fn acha_abas_por_assinatura_em(base: *mut u8) -> Option<(*mut usize, usize)> {
    if base.is_null() {
        return None;
    }
    let e_lfanew = le_u32(base.add(0x3C)) as usize;
    if e_lfanew < 0x40 || e_lfanew > 0x400 {
        return None;
    }
    let nt = base.add(e_lfanew);
    let nsec = le_u16(nt.add(6)) as usize;
    let opt_size = le_u16(nt.add(20)) as usize;
    let imagem = le_u32(nt.add(24 + 56)) as usize;
    let tabela = nt.add(24 + opt_size);
    let mut text = (0usize, 0usize);
    let mut dados: [(usize, usize); 8] = [(0, 0); 8];
    let mut ndados = 0usize;
    for k in 0..nsec.min(96) {
        let s = tabela.add(k * 40);
        let nome = std::slice::from_raw_parts(s, 8);
        let vsize = le_u32(s.add(8)) as usize;
        let va = le_u32(s.add(12)) as usize;
        if nome.starts_with(b".text") && nome[5] == 0 {
            text = (va, vsize);
        } else if ndados < dados.len() && (nome.starts_with(b".rdata") && nome[6] == 0 || nome.starts_with(b".data") && nome[5] == 0) {
            dados[ndados] = (va, vsize);
            ndados += 1;
        }
    }
    if text.1 < 64 || text.0 + text.1 > imagem {
        return None;
    }
    // a assinatura, uma vez só em todo o .text
    let ini = base.add(text.0);
    let fim = base.add(text.0 + text.1) as usize;
    let mut achado = 0usize;
    let mut n = 0;
    let mut p = ini as usize;
    while p + 16 <= fim {
        if le_u64(p as *const u8) == SIG_ABAS_8 && std::slice::from_raw_parts(p as *const u8, 16) == &SIG_ABAS[..] {
            achado = p - base as usize;
            n += 1;
            if n > 1 {
                return None;
            }
        }
        p += 1;
    }
    if n != 1 {
        return None;
    }
    let alvo = base as usize + achado;
    let mut res: Option<(*mut usize, usize)> = None;
    let mut varios = false;
    for d in &dados[..ndados] {
        if d.1 < 8 {
            continue;
        }
        let mut q = base.add(d.0) as usize;
        let qfim = base.add(d.0 + d.1 - 8) as usize;
        while q <= qfim {
            if le_usize(q as *const u8) == alvo {
                let r = q - base as usize;
                let mut tras = 0usize;
                while tras < 512 {
                    let passo = (tras + 1) * 8;
                    if r < passo {
                        break;
                    }
                    if !aponta_no_texto(base, text, (base as usize + r - passo) as *const u8) {
                        break;
                    }
                    tras += 1;
                }
                let mut adiante = 0usize;
                while adiante < 512 {
                    let depois = r + (adiante + 1) * 8;
                    if depois >= imagem {
                        break;
                    }
                    if !aponta_no_texto(base, text, (base as usize + depois) as *const u8) {
                        break;
                    }
                    adiante += 1;
                }
                if tras == VAGA_ABAS && tras + adiante + 1 == TAM_TABELA_ABAS {
                    if res.is_some() {
                        varios = true;
                    } else {
                        res = Some((q as *mut usize, alvo));
                    }
                }
            }
            q += 8;
        }
    }
    if varios {
        None
    } else {
        res
    }
}
/// este módulo já foi varrido? (uma vez por módulo, não uma vez por sessão)
fn modulo_varrido(base: *mut u8) -> bool {
    let b = base as isize;
    if b == 0 {
        return true;
    }
    G_VARRIDOS.iter().any(|a| a.load(Ordering::SeqCst) == b)
}
fn marca_modulo_varrido(base: *mut u8) {
    let b = base as isize;
    if b == 0 {
        return;
    }
    for a in G_VARRIDOS.iter() {
        if a.compare_exchange(0, b, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            return;
        }
        if a.load(Ordering::SeqCst) == b {
            return;
        }
    }
}
/// põe o ponteiro do gancho na vaga e guarda a função original
unsafe fn poe_gancho_abas(slot: *mut usize, func: usize) -> bool {
    let mut old = PAGE_PROTECTION_FLAGS(0);
    if VirtualProtect(slot as *const _, std::mem::size_of::<usize>(), PAGE_READWRITE, &mut old).is_err() {
        return false;
    }
    G_LP_ORIG.store(func as isize, Ordering::SeqCst);
    std::ptr::write_volatile(slot, layout_params_hook as *const () as usize);
    let _ = VirtualProtect(slot as *const _, std::mem::size_of::<usize>(), old, &mut old);
    G_LP_SLOT.store(slot as isize, Ordering::SeqCst);
    true
}
/// PROVA: só no Chrome de teste aberto com --wacos-teste-abas
pub fn prova_abas() -> bool {
    unsafe { GetCommandLineW().to_string().unwrap_or_default().contains("--wacos-teste-abas") }
}
/// liga (true) ou desfaz (false). true: o gancho está posto (agora ou antes)
pub fn gancho_abas(on: bool) -> bool {
    unsafe {
        let slot = G_LP_SLOT.load(Ordering::SeqCst) as *mut usize;
        if !on {
            if !slot.is_null() && *slot == layout_params_hook as *const () as usize {
                let mut old = PAGE_PROTECTION_FLAGS(0);
                if VirtualProtect(slot as *const _, std::mem::size_of::<usize>(), PAGE_READWRITE, &mut old).is_ok() {
                    std::ptr::write_volatile(slot, G_LP_ORIG.load(Ordering::SeqCst) as usize);
                    let _ = VirtualProtect(slot as *const _, std::mem::size_of::<usize>(), old, &mut old);
                }
            }
            G_LP_SLOT.store(0, Ordering::SeqCst);
            return false;
        }
        if !slot.is_null() {
            return *slot == layout_params_hook as *const () as usize;
        }
        use comum::windows::Win32::System::Diagnostics::Debug::*;
        use comum::windows::Win32::System::SystemServices::IMAGE_DOS_HEADER;
        for e in &G_GANCHOS {
            let Ok(m) = GetModuleHandleW(pc(&wz(e.dll))) else { continue };
            let base = m.0 as *mut u8;
            let dos = &*(base as *const IMAGE_DOS_HEADER);
            #[cfg(target_pointer_width = "64")]
            let size = (*(base.add(dos.e_lfanew as usize) as *const IMAGE_NT_HEADERS64)).OptionalHeader.SizeOfImage as usize;
            #[cfg(target_pointer_width = "32")]
            let size = (*(base.add(dos.e_lfanew as usize) as *const IMAGE_NT_HEADERS32)).OptionalHeader.SizeOfImage as usize;
            if e.vt as usize + (e.slot + 1) * std::mem::size_of::<usize>() > size || e.func as usize + e.sig.len() > size {
                continue;
            }
            let slot = (base.add(e.vt as usize) as *mut usize).add(e.slot);
            let func = base.add(e.func as usize);
            if *slot != func as usize || std::slice::from_raw_parts(func, 16) != e.sig {
                continue; // outra versão: não mexe
            }
            if poe_gancho_abas(slot, func as usize) {
                return true;
            }
        }
        // versão fora da tabela: o Chrome se atualiza sozinho e cada build recompila o chrome.dll (os endereços da tabela
        // mudam; 157 -> 158.37 -> 158.108 é o caso real de 27/11 a 05/12). Antes, sem a versão na tabela a faixa inteira
        // "recusava" e os botões do Mac sumiam (issues #529 #545 #520 #562 #564 #524). Agora acha pela assinatura, com a
        // conferência de vaga (123) e tamanho (144) que a busca de 02/12 não fazia. Se falhar, não mexe mais nesta sessão
        // já achou numa janela anterior deste processo (o Chrome abre várias): põe de novo na mesma vaga
        let ja = G_ABAS_SLOT.load(Ordering::SeqCst) as *mut usize;
        if !ja.is_null() && poe_gancho_abas(ja, G_ABAS_FUNC.load(Ordering::SeqCst) as usize) {
            return true;
        }
        // o código do Chromium não mora sempre no chrome.dll: o Chrome o compila lá, mas os apps Electron
        // (Tencent Docs, Discord, VS Code) compilam tudo dentro do próprio .exe. A assinatura e a conferência
        // de vaga (123) e tamanho (144) continuam as mesmas; muda só o módulo onde procurar. Cada módulo é
        // varrido uma vez só: falhar no .exe de um Electron não impede achar o chrome.dll aberto depois.
        let mut bases: [*mut u8; 6] = [std::ptr::null_mut(); 6];
        let mut n = 0usize;
        if let Ok(m) = GetModuleHandleW(None) {
            bases[n] = m.0 as *mut u8;
            n += 1;
        }
        for dll in ["chrome.dll", "msedge.dll", "libcef.dll", "opera_browser.dll", "vivaldi.dll"] {
            if let Ok(m) = GetModuleHandleW(pc(&wz(dll))) {
                let b = m.0 as *mut u8;
                if !b.is_null() && !bases[..n].contains(&b) && n < bases.len() {
                    bases[n] = b;
                    n += 1;
                }
            }
        }
        for b in &bases[..n] {
            if modulo_varrido(*b) {
                continue;
            }
            marca_modulo_varrido(*b);
            if let Some((slot, func)) = acha_abas_por_assinatura_em(*b) {
                if poe_gancho_abas(slot, func) {
                    G_ABAS_SLOT.store(slot as isize, Ordering::SeqCst);
                    G_ABAS_FUNC.store(func as isize, Ordering::SeqCst);
                    return true;
                }
            }
        }
    }
    false
}
