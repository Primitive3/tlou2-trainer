// UI Win32 nativa del TLOU2 Trainer - tema oscuro custom-draw (GDI, double-buffered)
// v2: animaciones de toggles, tooltips, atajos de teclado, drag desde header, pin topmost
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::{Game, CHEAT_NAMES};

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HDC = *mut c_void;
type HBRUSH = *mut c_void;
type HPEN = *mut c_void;
type HFONT = *mut c_void;
type HBITMAP = *mut c_void;
type HGDIOBJ = *mut c_void;
type HCURSOR = *mut c_void;
type HMENU = *mut c_void;
type WNDPROC = extern "system" fn(HWND, u32, usize, isize) -> isize;
type COLORREF = u32;

#[link(name = "user32")]
extern "C" {
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(ex: u32, cls: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32,
                       parent: HWND, menu: HMENU, hinst: HINSTANCE, param: *const c_void) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> isize;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> i32;
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> i32;
    fn GetClientRect(hwnd: HWND, rc: *mut RECT) -> i32;
    fn InvalidateRect(hwnd: HWND, rc: *const RECT, erase: i32) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn AdjustWindowRectEx(rc: *mut RECT, style: u32, menu: i32, ex: u32) -> i32;
    fn SetCursor(c: HCURSOR) -> HCURSOR;
    fn LoadCursorW(inst: HINSTANCE, name: *const u16) -> HCURSOR;
    fn SetProcessDPIAware() -> i32;
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn GetLastError() -> u32;
    fn TrackMouseEvent(ev: *mut TRACKMOUSEEVENT) -> i32;
    fn SetTimer(hwnd: HWND, id: usize, ms: u32, cb: *const c_void) -> usize;
    fn KillTimer(hwnd: HWND, id: usize) -> i32;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn ScreenToClient(hwnd: HWND, pt: *mut POINT) -> i32;
}
#[link(name = "gdi32")]
extern "C" {
    fn CreateFontW(h: i32, w: i32, esc: i32, inc: i32, weight: i32, italic: i32, underline: i32, strike: i32,
                   charset: i32, outprec: i32, clipsprec: i32, quality: i32, pitch: i32, face: *const u16) -> HFONT;
    fn CreateSolidBrush(c: COLORREF) -> HBRUSH;
    fn CreatePen(style: i32, w: i32, c: COLORREF) -> HPEN;
    fn SelectObject(hdc: HDC, o: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(o: HGDIOBJ) -> i32;
    fn DeleteDC(hdc: HDC) -> i32;
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn CreateCompatibleBitmap(hdc: HDC, w: i32, h: i32) -> HBITMAP;
    fn BitBlt(d: HDC, x: i32, y: i32, w: i32, h: i32, s: HDC, sx: i32, sy: i32, rop: u32) -> i32;
    fn FillRect(hdc: HDC, rc: *const RECT, b: HBRUSH) -> i32;
    fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, ew: i32, eh: i32) -> i32;
    fn Ellipse(hdc: HDC, l: i32, t: i32, r: i32, b: i32) -> i32;
    fn SetBkMode(hdc: HDC, m: i32) -> i32;
    fn SetTextColor(hdc: HDC, c: COLORREF) -> COLORREF;
    fn DrawTextW(hdc: HDC, s: *const u16, n: i32, rc: *mut RECT, fmt: u32) -> i32;
}
#[link(name = "dwmapi")]
extern "C" {
    fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, pv: *const u32, cb: u32) -> i32;
}

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32, style: u32, lpfnWndProc: WNDPROC, cbClsExtra: i32, cbWndExtra: i32,
    hInstance: HINSTANCE, hIcon: *mut c_void, hCursor: HCURSOR, hbrBackground: HBRUSH,
    lpszMenuName: *const u16, lpszClassName: *const u16, hIconSm: *mut c_void,
}
#[repr(C)]
struct MSG { hwnd: HWND, message: u32, wParam: usize, lParam: isize, time: u32, pt: POINT }
#[repr(C)]
struct POINT { x: i32, y: i32 }
#[repr(C)]
struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
struct PAINTSTRUCT { hdc: HDC, erasebkg: i32, rcPaint: RECT, fRestore: i32, fIncUpdate: i32, rgbReserved: [u8; 32] }
#[repr(C)]
struct TRACKMOUSEEVENT { cbSize: u32, dwFlags: u32, hwndTrack: HWND, dwHoverTime: u32 }

const SRCCOPY: u32 = 0x00CC0020;
const DT_CALCRECT: u32 = 0x400;
const DT_WORDBREAK: u32 = 0x10;
const WM_APP: u32 = 0x1000;
const WM_APP_CONNECT: u32 = WM_APP + 1;
const IDC_HAND: u16 = 32649;
const TME_LEAVE: u32 = 0x2;
const WIN_W: i32 = 460;
const WIN_H: i32 = 680;
const TIMER_ANIM: usize = 1;
const TIMER_TIP: usize = 2;
const ID_PIN: i32 = 30;

// ---- colores (COLORREF = 0x00BBGGRR) ----
const fn rgb(r: u8, g: u8, b: u8) -> COLORREF { (r as COLORREF) | ((g as COLORREF) << 8) | ((b as COLORREF) << 16) }
const C_BG: COLORREF = rgb(0x17, 0x17, 0x1B);
const C_CARD: COLORREF = rgb(0x23, 0x23, 0x29);
const C_CARD_HOVER: COLORREF = rgb(0x2C, 0x2C, 0x34);
const C_CARD_PRESS: COLORREF = rgb(0x1C, 0x1C, 0x22);
const C_BORDER: COLORREF = rgb(0x34, 0x34, 0x3E);
const C_TEXT: COLORREF = rgb(0xE8, 0xE8, 0xEA);
const C_TEXT_MUTED: COLORREF = rgb(0x9A, 0x9A, 0xA2);
const C_GREEN: COLORREF = rgb(0x3F, 0xB9, 0x50);
const C_OFF_TRACK: COLORREF = rgb(0x3A, 0x3A, 0x44);
const C_OFF_DOT: COLORREF = rgb(0x4A, 0x4A, 0x54);
const C_WHITE: COLORREF = rgb(0xFF, 0xFF, 0xFF);
const C_BLUE: COLORREF = rgb(0x58, 0xA6, 0xFF);
const C_RED: COLORREF = rgb(0xF8, 0x51, 0x49);
const C_AMBER: COLORREF = rgb(0xD2, 0x99, 0x22);
const C_EMBER: COLORREF = rgb(0xD4, 0x55, 0x2E);
const C_STATUS_BG: COLORREF = rgb(0x1D, 0x1D, 0x22);
const C_ACTION_BG: COLORREF = rgb(0x26, 0x26, 0x2E);
const C_ACTION_HOVER: COLORREF = rgb(0x32, 0x32, 0x3C);
const C_TIP_BG: COLORREF = rgb(0x1D, 0x1D, 0x24);
const C_TIP_BORDER: COLORREF = rgb(0x4A, 0x4A, 0x56);

// ---- datos por cheat ----
const CHEAT_KEYS: [&str; 11] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-"];
const CHEAT_DESC: [&str; 11] = [
    "La vida nunca baja: mutantes, caidas y disparos dejan de importar.",
    "Corre, esquiva y trepa sin gastar resistencia.",
    "Buceo sin limite: bajo el agua todo el tiempo que quieras.",
    "El arma nunca necesita recargarse: gatillo infinito.",
    "Lanzallamas con fuego continuo, sin recargas.",
    "Supervivientes, materiales, municion y puntos sin fin.",
    "Las armas no se desgastan ni se rompen.",
    "Se elimina el balanceo del arma al apuntar.",
    "Sin dispersion: todo disparo va directo a la mira.",
    "Cero patada del arma al disparar.",
    "Cadencia de fuego aumentada.",
];

// ---- estado global de UI ----
struct UiState { hot: AtomicI32, press: AtomicI32 }
static UI: OnceLock<UiState> = OnceLock::new();
static GAME: OnceLock<std::sync::Arc<Mutex<Game>>> = OnceLock::new();
static STATUS: OnceLock<Mutex<(String, COLORREF)>> = OnceLock::new();
static HWND_G: OnceLock<usize> = OnceLock::new();
static ANIM: OnceLock<Mutex<Vec<f32>>> = OnceLock::new();
static TIP: OnceLock<Mutex<Option<(usize, i32, i32)>>> = OnceLock::new();
static MOUSE: OnceLock<Mutex<(i32, i32)>> = OnceLock::new();
static SCANNING: OnceLock<AtomicBool> = OnceLock::new();
static TOPMOST: OnceLock<AtomicBool> = OnceLock::new();
struct Fonts { title: usize, sub: usize, body: usize, action: usize, small: usize, mono: usize }
static FONTS: OnceLock<Fonts> = OnceLock::new();

fn ui() -> &'static UiState { UI.get().unwrap() }
fn w(s: &str) -> Vec<u16> { let mut v: Vec<u16> = s.encode_utf16().collect(); v.push(0); v }
fn hwnd() -> HWND { HWND_G.get().copied().unwrap_or(0) as HWND }
fn fonts() -> &'static Fonts { FONTS.get().unwrap() }

fn invalidate_all() { unsafe { InvalidateRect(hwnd(), std::ptr::null(), 0); } }
fn invalidate_rect(r: (i32, i32, i32, i32)) {
    let rc = RECT { left: r.0 - 2, top: r.1 - 2, right: r.0 + r.2 + 2, bottom: r.1 + r.3 + 2 };
    unsafe { InvalidateRect(hwnd(), &rc, 0); }
}
fn set_status(text: &str, color: COLORREF) {
    *STATUS.get().unwrap().lock().unwrap() = (text.to_string(), color);
    invalidate_all();
}

// ---- layout ----
fn row_rect(i: usize) -> (i32, i32, i32, i32) { (14, 76 + (i as i32) * 46, 432, 40) }
fn action_rect(i: usize) -> (i32, i32, i32, i32) { (14 + (i as i32) * 146, 588, 138, 40) }
fn status_rect() -> (i32, i32, i32, i32) { (14, 640, 432, 28) }
fn pin_rect() -> (i32, i32, i32, i32) { (400, 12, 32, 32) }
fn in_rect(px: i32, py: i32, r: (i32, i32, i32, i32)) -> bool { px >= r.0 && px < r.0 + r.2 && py >= r.1 && py < r.1 + r.3 }
fn id_at(x: i32, y: i32) -> i32 {
    if in_rect(x, y, pin_rect()) { return ID_PIN; }
    for i in 0..11usize { if in_rect(x, y, row_rect(i)) { return i as i32; } }
    for a in 0..3usize { if in_rect(x, y, action_rect(a)) { return 20 + a as i32; } }
    -1
}
fn rect_of(id: i32) -> Option<(i32, i32, i32, i32)> {
    if id == ID_PIN { Some(pin_rect()) }
    else if id >= 0 && id < 11 { Some(row_rect(id as usize)) }
    else if id >= 20 && id < 23 { Some(action_rect((id - 20) as usize)) }
    else { None }
}

// ---- helpers de color/animacion ----
fn lerp_color(a: COLORREF, b: COLORREF, t: f32) -> COLORREF {
    let t = t.clamp(0.0, 1.0);
    let ch = |ai: u32, bi: u32| (ai as f32 + (bi as f32 - ai as f32) * t) as u32;
    ch(a & 0xFF, b & 0xFF) | (ch((a >> 8) & 0xFF, (b >> 8) & 0xFF) << 8) | (ch((a >> 16) & 0xFF, (b >> 16) & 0xFF) << 16)
}
fn ease(t: f32) -> f32 { t * t * (3.0 - 2.0 * t) }

// ---- dibujo ----
unsafe fn fill_card(hdc: HDC, r: (i32, i32, i32, i32), fill: COLORREF, border: COLORREF) {
    let br = CreateSolidBrush(fill);
    let pen = CreatePen(0, 1, border);
    let ob = SelectObject(hdc, br as HGDIOBJ);
    let op = SelectObject(hdc, pen as HGDIOBJ);
    RoundRect(hdc, r.0, r.1, r.0 + r.2, r.1 + r.3, 10, 10);
    SelectObject(hdc, ob as HGDIOBJ);
    SelectObject(hdc, op as HGDIOBJ);
    DeleteObject(br as HGDIOBJ);
    DeleteObject(pen as HGDIOBJ);
}
unsafe fn fill_rect_raw(hdc: HDC, x: i32, y: i32, ww: i32, hh: i32, color: COLORREF) {
    let br = CreateSolidBrush(color);
    let fr = RECT { left: x, top: y, right: x + ww, bottom: y + hh };
    FillRect(hdc, &fr, br);
    DeleteObject(br as HGDIOBJ);
}
unsafe fn fill_circle(hdc: HDC, cx: i32, cy: i32, rad: i32, color: COLORREF) {
    let br = CreateSolidBrush(color);
    let pen = CreatePen(0, 1, color);
    let ob = SelectObject(hdc, br as HGDIOBJ);
    let op = SelectObject(hdc, pen as HGDIOBJ);
    Ellipse(hdc, cx - rad, cy - rad, cx + rad, cy + rad);
    SelectObject(hdc, ob as HGDIOBJ);
    SelectObject(hdc, op as HGDIOBJ);
    DeleteObject(br as HGDIOBJ);
    DeleteObject(pen as HGDIOBJ);
}
unsafe fn text(hdc: HDC, s: &str, r: (i32, i32, i32, i32), color: COLORREF, font: HFONT, center: bool) {
    let t = w(s);
    let old = SelectObject(hdc, font as HGDIOBJ);
    SetBkMode(hdc, 1);
    SetTextColor(hdc, color);
    let mut rc = RECT { left: r.0, top: r.1, right: r.0 + r.2, bottom: r.1 + r.3 };
    let mut fmt = 0x200u32 | 0x20 | 0x4 | 0x8000; // NOPREFIX|SINGLELINE|VCENTER|END_ELLIPSIS
    if center { fmt |= 0x1; }
    DrawTextW(hdc, t.as_ptr(), -1, &mut rc, fmt);
    SelectObject(hdc, old as HGDIOBJ);
}
unsafe fn text_wrap(hdc: HDC, s: &str, r: (i32, i32, i32, i32), color: COLORREF, font: HFONT) {
    let t = w(s);
    let old = SelectObject(hdc, font as HGDIOBJ);
    SetBkMode(hdc, 1);
    SetTextColor(hdc, color);
    let mut rc = RECT { left: r.0, top: r.1, right: r.0 + r.2, bottom: r.1 + r.3 };
    DrawTextW(hdc, t.as_ptr(), -1, &mut rc, 0x200 | DT_WORDBREAK);
    SelectObject(hdc, old as HGDIOBJ);
}
unsafe fn measure(hdc: HDC, s: &str, font: HFONT) -> i32 {
    let t = w(s);
    let old = SelectObject(hdc, font as HGDIOBJ);
    let mut rc = RECT { left: 0, top: 0, right: 2000, bottom: 40 };
    DrawTextW(hdc, t.as_ptr(), -1, &mut rc, 0x200 | 0x20 | DT_CALCRECT);
    SelectObject(hdc, old as HGDIOBJ);
    rc.right - rc.left
}

unsafe fn toggle_pill(hdc: HDC, x: i32, y: i32, t: f32) {
    let (pw, ph) = (44, 22);
    let e = ease(t);
    let track = lerp_color(C_OFF_TRACK, C_GREEN, e);
    fill_card(hdc, (x, y, pw, ph), track, track);
    let kr = 8;
    let x0 = (x + 2) as f32;
    let x1 = (x + pw - 2 - 2 * kr) as f32;
    let kx = x0 + (x1 - x0) * e;
    fill_circle(hdc, kx as i32 + kr, y + ph / 2, kr, C_WHITE);
}
unsafe fn draw_row(hdc: HDC, i: usize) {
    let r = row_rect(i);
    let g = GAME.get().unwrap().clone();
    let on = g.lock().unwrap().state(i + 1);
    let t = ANIM.get().unwrap().lock().unwrap()[i];
    let hot = ui().hot.load(Ordering::Relaxed) == i as i32;
    let press = ui().press.load(Ordering::Relaxed) == i as i32;
    let (fill, mut border) = if press { (C_CARD_PRESS, C_BORDER) }
        else if hot { (C_CARD_HOVER, rgb(0x44, 0x44, 0x50)) }
        else { (C_CARD, if t > 0.05 { lerp_color(C_BORDER, C_GREEN, 0.35 * t) } else { C_BORDER }) };
    fill_card(hdc, r, fill, border);
    // acento ember al hover (costado izquierdo)
    if hot && !press { fill_rect_raw(hdc, r.0 + 3, r.1 + 8, 3, r.3 - 16, C_EMBER); }
    let cy = r.1 + r.3 / 2;
    // LED con glow
    if t > 0.4 { fill_circle(hdc, r.0 + 22, cy, 9, rgb(0x1F, 0x38, 0x23)); }
    fill_circle(hdc, r.0 + 22, cy, 5 + (t * 1.5) as i32, lerp_color(C_OFF_DOT, C_GREEN, t));
    // nombre
    let name_color = if on { C_TEXT } else { C_TEXT_MUTED };
    text(hdc, CHEAT_NAMES[i], (r.0 + 38, r.1, r.2 - 138, r.3), name_color, (fonts().body as HFONT), false);
    // badge de tecla rapida
    let keyr = (r.0 + r.2 - 94, cy - 9, 22, 18);
    fill_card(hdc, keyr, if hot { rgb(0x33, 0x26, 0x20) } else { rgb(0x1E, 0x1E, 0x24) }, if hot { C_EMBER } else { C_BORDER });
    text(hdc, CHEAT_KEYS[i], keyr, if hot { C_EMBER } else { C_TEXT_MUTED }, (fonts().mono as HFONT), true);
    // switch animado
    toggle_pill(hdc, r.0 + r.2 - 60, cy - 11, t);
}
unsafe fn draw_action(hdc: HDC, i: usize) {
    let r = action_rect(i);
    let hot = ui().hot.load(Ordering::Relaxed) == 20 + i as i32;
    let press = ui().press.load(Ordering::Relaxed) == 20 + i as i32;
    let (fill, txt) = match i {
        0 => (if hot { C_ACTION_HOVER } else { C_ACTION_BG }, C_GREEN),
        1 => (if hot { C_ACTION_HOVER } else { C_ACTION_BG }, C_TEXT),
        _ => (if hot { C_ACTION_HOVER } else { C_ACTION_BG }, C_BLUE),
    };
    let (fill, border) = if press { (C_CARD_PRESS, C_BORDER) } else { (fill, C_BORDER) };
    fill_card(hdc, r, fill, border);
    let labels = ["Activar todo", "Desactivar todo", "Adjuntar juego"];
    text(hdc, labels[i], r, txt, (fonts().action as HFONT), true);
}
unsafe fn draw_pin(hdc: HDC) {
    let r = pin_rect();
    let on = TOPMOST.get().unwrap().load(Ordering::Relaxed);
    let hot = ui().hot.load(Ordering::Relaxed) == ID_PIN;
    if hot { fill_card(hdc, r, C_CARD_HOVER, C_BORDER); }
    let c = if on { C_GREEN } else { C_TEXT_MUTED };
    let cx = r.0 + r.2 / 2;
    let cy = r.1 + r.3 / 2 - 2;
    if on { fill_circle(hdc, cx, cy, 8, rgb(0x1F, 0x38, 0x23)); }
    fill_circle(hdc, cx, cy, 5, c);
    fill_rect_raw(hdc, cx - 1, cy + 4, 2, 9, c);
}
unsafe fn draw_chip(hdc: HDC) {
    let scanning = SCANNING.get().unwrap().load(Ordering::Relaxed);
    let g = GAME.get().unwrap().clone();
    let gg = g.lock().unwrap();
    let n = (0..11usize).filter(|i| gg.state(i + 1)).count();
    let connected = gg.connected;
    drop(gg);
    let (label, col) = if scanning { ("ESCANEANDO".to_string(), C_AMBER) }
        else if connected { (format!("CONECTADO {}/11", n), C_GREEN) }
        else { ("SIN JUEGO".to_string(), C_RED) };
    let tw = measure(hdc, &label, fonts().mono as HFONT);
    let x = 392 - tw;
    text(hdc, &label, (x, 14, tw, 18), C_TEXT_MUTED, (fonts().mono as HFONT), false);
    fill_circle(hdc, x - 11, 23, 3, col);
}
unsafe fn draw_status(hdc: HDC) {
    let r = status_rect();
    fill_rect_raw(hdc, r.0, r.1, r.2, r.3, C_STATUS_BG);
    let (msg, color) = STATUS.get().unwrap().lock().unwrap().clone();
    fill_circle(hdc, r.0 + 14, r.1 + r.3 / 2, 4, color);
    text(hdc, &msg, (r.0 + 26, r.1, r.2 - 26, r.3), C_TEXT_MUTED, (fonts().small as HFONT), false);
}
unsafe fn draw_tip(hdc: HDC) {
    let tip = *TIP.get().unwrap().lock().unwrap();
    let Some((id, mx, my)) = tip else { return; };
    let (tw, th) = (320, 66);
    let mut x = mx + 16;
    let mut y = my + 20;
    if x + tw > WIN_W - 8 { x = mx - tw - 12; }
    if y + th > WIN_H - 8 { y = my - th - 12; }
    if x < 4 { x = 4; }
    if y < 4 { y = 4; }
    fill_card(hdc, (x, y, tw, th), C_TIP_BG, C_TIP_BORDER);
    let title = format!("{}   tecla [{}]", CHEAT_NAMES[id], CHEAT_KEYS[id]);
    text(hdc, &title, (x + 12, y + 8, tw - 24, 18), C_TEXT, (fonts().body as HFONT), false);
    text_wrap(hdc, CHEAT_DESC[id], (x + 12, y + 30, tw - 24, 30), C_TEXT_MUTED, (fonts().small as HFONT));
}
unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut rc);
    let (w, h) = (rc.right - rc.left, rc.bottom - rc.top);
    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old = SelectObject(mem, bmp as HGDIOBJ);
    let br = CreateSolidBrush(C_BG);
    FillRect(mem, &rc, br);
    DeleteObject(br as HGDIOBJ);
    // header
    text(mem, "TLOU2 TRAINER", (16, 14, 300, 26), C_TEXT, (fonts().title as HFONT), false);
    text(mem, "The Last of Us Part II Remastered  ·  v1.6.10721.0105", (16, 42, 428, 16), C_TEXT_MUTED, (fonts().sub as HFONT), false);
    draw_chip(mem);
    draw_pin(mem);
    let lbr = CreateSolidBrush(C_BORDER);
    let lrc = RECT { left: 16, top: 66, right: 444, bottom: 67 };
    FillRect(mem, &lrc, lbr);
    DeleteObject(lbr as HGDIOBJ);
    for i in 0..11usize { draw_row(mem, i); }
    for a in 0..3usize { draw_action(mem, a); }
    draw_status(mem);
    draw_tip(mem);
    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old as HGDIOBJ);
    DeleteObject(bmp as HGDIOBJ);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

// ---- animaciones ----
fn ensure_anim_timer() { unsafe { SetTimer(hwnd(), TIMER_ANIM, 16, std::ptr::null()); } }
fn anim_step() {
    unsafe {
        let g = GAME.get().unwrap().clone();
        let states: Vec<bool> = (1..=11usize).map(|i| g.lock().unwrap().state(i)).collect();
        let mut anim = ANIM.get().unwrap().lock().unwrap();
        let mut settled = true;
        for i in 0..11usize {
            let target = if states[i] { 1.0f32 } else { 0.0f32 };
            let cur = anim[i];
            if (cur - target).abs() > 0.01 {
                anim[i] = if target > cur { (cur + 0.15).min(target) } else { (cur - 0.15).max(target) };
                settled = false;
                invalidate_rect(row_rect(i));
            } else { anim[i] = target; }
        }
        if settled { KillTimer(hwnd(), TIMER_ANIM); }
    }
}

// ---- tooltip ----
fn clear_tip() {
    unsafe { KillTimer(hwnd(), TIMER_TIP); }
    let mut t = TIP.get().unwrap().lock().unwrap();
    if t.take().is_some() { invalidate_all(); }
}
fn show_tip() {
    let id = ui().hot.load(Ordering::Relaxed);
    if id >= 0 && id < 11 {
        let (mx, my) = *MOUSE.get().unwrap().lock().unwrap();
        *TIP.get().unwrap().lock().unwrap() = Some((id as usize, mx, my));
        invalidate_all();
    }
}

// ---- acciones ----
fn toggle_topmost() {
    unsafe {
        let on = !TOPMOST.get().unwrap().load(Ordering::Relaxed);
        TOPMOST.get().unwrap().store(on, Ordering::Relaxed);
        SetWindowPos(hwnd(), if on { (-1isize) as HWND } else { (-2isize) as HWND }, 0, 0, 0, 0, 0x0003);
        invalidate_rect(pin_rect());
        set_status(if on { "Ventana siempre al frente" } else { "Ventana ya no esta al frente" },
                   if on { C_GREEN } else { C_TEXT_MUTED });
    }
}
fn perform(id: i32) {
    let g = GAME.get().unwrap().clone();
    match id {
        0..=10 => {
            let i = id as usize;
            let mut gg = g.lock().unwrap();
            match gg.toggle(i + 1) {
                Some(on) => {
                    drop(gg);
                    ensure_anim_timer();
                    set_status(&format!("{}: {}", CHEAT_NAMES[i], if on { "ACTIVADO" } else { "desactivado" }),
                               if on { C_GREEN } else { C_TEXT_MUTED });
                }
                None => { drop(gg); set_status("Juego no adjunto - apreta 'Adjuntar juego' o tecla R", C_RED); }
            }
        }
        20 => {
            let mut gg = g.lock().unwrap();
            if gg.connected { gg.enable_all(); drop(gg); ensure_anim_timer(); set_status("Los 11 mods activados", C_GREEN); }
            else { drop(gg); set_status("Juego no adjunto - nada que activar", C_RED); }
        }
        21 => {
            let mut gg = g.lock().unwrap();
            if gg.connected { gg.disable_all(); drop(gg); ensure_anim_timer(); set_status("Los 11 mods desactivados", C_TEXT_MUTED); }
            else { drop(gg); set_status("Juego no adjunto - nada que desactivar", C_RED); }
        }
        22 => { set_status("Buscando tlou-ii.exe...", C_TEXT_MUTED); spawn_connect(); }
        ID_PIN => toggle_topmost(),
        _ => {}
    }
}
fn spawn_connect() {
    SCANNING.get().unwrap().store(true, Ordering::Relaxed);
    invalidate_all();
    let g = GAME.get().unwrap().clone();
    std::thread::spawn(move || {
        {
            let mut gg = g.lock().unwrap();
            gg.handle = -1;
            gg.connected = false;
            gg.hits.clear();
            gg.grt.clear();
            gg.prt.clear();
            let _ = gg.connect();
        }
        unsafe { PostMessageW(hwnd(), WM_APP_CONNECT, 0, 0); }
    });
}

extern "system" fn wndproc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        0x0010 => unsafe { DestroyWindow(h); 0 }, // WM_CLOSE
        0x0002 => unsafe { // WM_DESTROY
            GAME.get().unwrap().lock().unwrap().disable_all();
            PostQuitMessage(0); 0
        }
        0x000F => unsafe { paint(h); 0 }, // WM_PAINT
        0x0014 => 1, // WM_ERASEBKGND
        0x0113 => { // WM_TIMER
            if wp == TIMER_ANIM { anim_step(); }
            else if wp == TIMER_TIP { show_tip(); }
            0
        }
        0x0200 => { // WM_MOUSEMOVE
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            *MOUSE.get().unwrap().lock().unwrap() = (x, y);
            let id = id_at(x, y);
            let old = ui().hot.swap(id, Ordering::Relaxed);
            if old != id {
                if let Some(r) = rect_of(old) { invalidate_rect(r); }
                if let Some(r) = rect_of(id) { invalidate_rect(r); }
                clear_tip();
                if id >= 0 && id < 11 { unsafe { SetTimer(h, TIMER_TIP, 450, std::ptr::null()); } }
                let ev = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                unsafe { TrackMouseEvent(&ev as *const TRACKMOUSEEVENT as *mut TRACKMOUSEEVENT); }
            }
            0
        }
        0x0003 => { // WM_LBUTTONDOWN
            clear_tip();
            ui().press.store(id_at((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32), Ordering::Relaxed);
            if let Some(r) = rect_of(ui().press.load(Ordering::Relaxed)) { invalidate_rect(r); }
            0
        }
        0x0005 => { // WM_LBUTTONUP
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let id = id_at(x, y);
            let press = ui().press.load(Ordering::Relaxed);
            ui().press.store(-1, Ordering::Relaxed);
            if press >= 0 && press == id { perform(id); }
            if let Some(r) = rect_of(press) { invalidate_rect(r); }
            0
        }
        0x02A3 => { // WM_MOUSELEAVE
            clear_tip();
            let old = ui().hot.swap(-1, Ordering::Relaxed);
            if let Some(r) = rect_of(old) { invalidate_rect(r); }
            0
        }
        0x0084 => { // WM_NCHITTEST: arrastrar la ventana desde el header (salvo el pin)
            let sx = (lp & 0xFFFF) as i16 as i32;
            let sy = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let mut pt = POINT { x: sx, y: sy };
            unsafe {
                ScreenToClient(h, &mut pt);
                if in_rect(pt.x, pt.y, pin_rect()) { return 1; } // HTCLIENT
                if pt.y >= 0 && pt.y < 66 { return 2; } // HTCAPTION
            }
            unsafe { DefWindowProcW(h, msg, wp, lp) }
        }
        0x0021 => { // WM_SETCURSOR
            unsafe {
                if ui().hot.load(Ordering::Relaxed) >= 0 {
                    SetCursor(LoadCursorW(0 as HINSTANCE, IDC_HAND as *const u16));
                    return 1;
                }
            }
            0
        }
        0x0102 => { // WM_CHAR: atajos de teclado
            if (lp as u32 & 0x4000_0000) != 0 { return 0; } // tecla repetida
            let c = (wp & 0xFF) as u8;
            match c {
                b'1'..=b'9' => perform((c - b'1') as i32),
                b'0' => perform(9),
                b'-' => perform(10),
                b'a' | b'A' => perform(20),
                b'd' | b'D' => perform(21),
                b'r' | b'R' => perform(22),
                b't' | b'T' => toggle_topmost(),
                _ => {}
            }
            0
        }
        0x0100 => { // WM_KEYDOWN
            if wp == 0x2B { unsafe { DestroyWindow(h); } } // Escape
            0
        }
        _ if msg == WM_APP_CONNECT => { // conexion terminada
            SCANNING.get().unwrap().store(false, Ordering::Relaxed);
            let g = GAME.get().unwrap().clone();
            let gg = g.lock().unwrap();
            if gg.connected { set_status("Conectado a tlou-ii.exe - 16 firmas OK", C_GREEN); }
            else { set_status("Juego no encontrado - abri tlou-ii.exe y apreta 'Adjuntar juego'", C_RED); }
            drop(gg);
            invalidate_all();
            0
        }
        _ => unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
}

pub fn run() {
    unsafe { SetProcessDPIAware(); }
    let game = std::sync::Arc::new(Mutex::new(Game::new()));
    let _ = GAME.set(game.clone());
    let _ = UI.set(UiState { hot: AtomicI32::new(-1), press: AtomicI32::new(-1) });
    let _ = STATUS.set(Mutex::new((String::new(), C_TEXT_MUTED)));
    let _ = ANIM.set(Mutex::new(vec![0.0f32; 11]));
    let _ = TIP.set(Mutex::new(None));
    let _ = MOUSE.set(Mutex::new((0, 0)));
    let _ = SCANNING.set(AtomicBool::new(false));
    let _ = TOPMOST.set(AtomicBool::new(false));

    unsafe {
        let hinst = GetModuleHandleW(0 as *const u16);
        let cls = w("TLOU2TrainerWnd");
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 3, lpfnWndProc: wndproc, cbClsExtra: 0, cbWndExtra: 0,
            hInstance: hinst, hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(0 as HINSTANCE, 32512 as *const u16),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(), lpszClassName: cls.as_ptr(), hIconSm: std::ptr::null_mut(),
        };
        let _atom = RegisterClassExW(&wc);
        let _e1 = GetLastError();

        let style = 0x00C00000 | 0x00080000 | 0x00020000; // caption|sysmenu|minimize (no resizable)
        let mut rc = RECT { left: 0, top: 0, right: WIN_W, bottom: WIN_H };
        AdjustWindowRectEx(&mut rc, style, 0, 0);
        let ww = rc.right - rc.left;
        let wh = rc.bottom - rc.top;
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let x = (sw - ww) / 2;
        let y = sh / 6;
        let title = w("TLOU2 Trainer");
        let hw = CreateWindowExW(0, cls.as_ptr(), title.as_ptr(), style | 0x10000000, x, y, ww, wh,
                                 0 as HWND, 0 as HMENU, hinst, std::ptr::null_mut());
        let _e2 = GetLastError();
        let _ = HWND_G.set(hw as usize);
        let one: u32 = 1;
        DwmSetWindowAttribute(hw, 20, &one, 4); // barra de titulo oscura

        let mk = |hgt: i32, weight: i32, face: &str| -> HFONT {
            CreateFontW(-hgt, 0, 0, 0, weight, 0, 0, 0, 0, 0, 0, 5, 0, w(face).as_ptr())
        };
        let _ = FONTS.set(Fonts {
            title: mk(17, 700, "Segoe UI") as usize,
            sub: mk(12, 400, "Segoe UI") as usize,
            body: mk(14, 500, "Segoe UI") as usize,
            action: mk(13, 600, "Segoe UI") as usize,
            small: mk(12, 400, "Segoe UI") as usize,
            mono: mk(11, 400, "Consolas") as usize,
        });

        spawn_connect();

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0 as HWND, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
