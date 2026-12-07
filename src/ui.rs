// UI Win32 nativa del TLOU2 Trainer - tema oscuro custom-draw (GDI, double-buffered)
use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, Ordering};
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
const DT_CENTER: u32 = 0x1;
const DT_VCENTER: u32 = 0x4;
const DT_SINGLELINE: u32 = 0x20;
const DT_NOPREFIX: u32 = 0x200;
const DT_END_ELLIPSIS: u32 = 0x8000;
const WM_APP: u32 = 0x1000;
const WM_APP_CONNECT: u32 = WM_APP + 1;
const IDC_HAND: u16 = 32649;
const TME_LEAVE: u32 = 0x2;
const WIN_W: i32 = 460;
const WIN_H: i32 = 680;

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
const C_STATUS_BG: COLORREF = rgb(0x1D, 0x1D, 0x22);
const C_ACTION_BG: COLORREF = rgb(0x26, 0x26, 0x2E);
const C_ACTION_HOVER: COLORREF = rgb(0x32, 0x32, 0x3C);

// ---- estado global de UI ----
struct UiState { hot: AtomicI32, press: AtomicI32 }
static UI: OnceLock<UiState> = OnceLock::new();
static GAME: OnceLock<std::sync::Arc<Mutex<Game>>> = OnceLock::new();
static STATUS: OnceLock<Mutex<(String, COLORREF)>> = OnceLock::new();
static HWND_G: OnceLock<usize> = OnceLock::new();
struct Fonts { title: usize, sub: usize, body: usize, action: usize, small: usize }
static FONTS: OnceLock<Fonts> = OnceLock::new();

fn ui() -> &'static UiState { UI.get().unwrap() }
fn w(s: &str) -> Vec<u16> { let mut v: Vec<u16> = s.encode_utf16().collect(); v.push(0); v }
fn hwnd() -> HWND { HWND_G.get().copied().unwrap_or(0) as HWND }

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
fn in_rect(px: i32, py: i32, r: (i32, i32, i32, i32)) -> bool { px >= r.0 && px < r.0 + r.2 && py >= r.1 && py < r.1 + r.3 }
fn id_at(x: i32, y: i32) -> i32 {
    for i in 0..11usize { if in_rect(x, y, row_rect(i)) { return i as i32; } }
    for a in 0..3usize { if in_rect(x, y, action_rect(a)) { return 20 + a as i32; } }
    -1
}
fn rect_of(id: i32) -> Option<(i32, i32, i32, i32)> {
    if id >= 0 && id < 11 { Some(row_rect(id as usize)) }
    else if id >= 20 && id < 23 { Some(action_rect((id - 20) as usize)) }
    else { None }
}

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
    let mut fmt = DT_NOPREFIX | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
    if center { fmt |= DT_CENTER; }
    DrawTextW(hdc, t.as_ptr(), -1, &mut rc, fmt);
    SelectObject(hdc, old as HGDIOBJ);
}
unsafe fn toggle_pill(hdc: HDC, x: i32, y: i32, on: bool) {
    let (pw, ph) = (44, 22);
    let track = if on { C_GREEN } else { C_OFF_TRACK };
    fill_card(hdc, (x, y, pw, ph), track, track);
    let kr = 8;
    let kx = if on { x + pw - 2 - 2 * kr } else { x + 2 };
    fill_circle(hdc, kx + kr, y + ph / 2, kr, C_WHITE);
}
unsafe fn draw_row(hdc: HDC, i: usize) {
    let r = row_rect(i);
    let g = GAME.get().unwrap().clone();
    let on = g.lock().unwrap().state(i + 1);
    let hot = ui().hot.load(Ordering::Relaxed) == i as i32;
    let press = ui().press.load(Ordering::Relaxed) == i as i32;
    let (fill, border) = if press { (C_CARD_PRESS, C_BORDER) }
        else if hot { (C_CARD_HOVER, rgb(0x44, 0x44, 0x50)) }
        else { (C_CARD, C_BORDER) };
    fill_card(hdc, r, fill, border);
    // LED
    let dot = if on { C_GREEN } else { C_OFF_DOT };
    fill_circle(hdc, r.0 + 22, r.1 + r.3 / 2, 5, dot);
    // nombre
    let name_color = if on { C_TEXT } else { C_TEXT_MUTED };
    text(hdc, CHEAT_NAMES[i], (r.0 + 38, r.1, r.2 - 38 - 60, r.3), name_color, (FONTS.get().unwrap().body as HFONT), false);
    // switch
    toggle_pill(hdc, r.0 + r.2 - 16 - 44, r.1 + (r.3 - 22) / 2, on);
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
    text(hdc, labels[i], r, txt, (FONTS.get().unwrap().action as HFONT), true);
}
unsafe fn draw_status(hdc: HDC) {
    let r = status_rect();
    let br = CreateSolidBrush(C_STATUS_BG);
    let fr = RECT { left: r.0, top: r.1, right: r.0 + r.2, bottom: r.1 + r.3 };
    FillRect(hdc, &fr, br);
    DeleteObject(br as HGDIOBJ);
    let (msg, color) = STATUS.get().unwrap().lock().unwrap().clone();
    fill_circle(hdc, r.0 + 14, r.1 + r.3 / 2, 4, color);
    text(hdc, &msg, (r.0 + 26, r.1, r.2 - 26, r.3), C_TEXT_MUTED, (FONTS.get().unwrap().small as HFONT), false);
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
    // fondo
    let br = CreateSolidBrush(C_BG);
    FillRect(mem, &rc, br);
    DeleteObject(br as HGDIOBJ);
    // header
    text(mem, "TLOU2 TRAINER", (16, 14, 300, 26), C_TEXT, (FONTS.get().unwrap().title as HFONT), false);
    text(mem, "The Last of Us Part II Remastered  ·  v1.6.10721.0105", (16, 42, 428, 16), C_TEXT_MUTED, (FONTS.get().unwrap().sub as HFONT), false);
    let lbr = CreateSolidBrush(C_BORDER);
    let lrc = RECT { left: 16, top: 66, right: 444, bottom: 67 };
    FillRect(mem, &lrc, lbr);
    DeleteObject(lbr as HGDIOBJ);
    // filas
    for i in 0..11usize { draw_row(mem, i); }
    // acciones
    for a in 0..3usize { draw_action(mem, a); }
    // estado
    draw_status(mem);
    // volcar
    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old as HGDIOBJ);
    DeleteObject(bmp as HGDIOBJ);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

// ---- acciones ----
fn perform(id: i32) {
    let g = GAME.get().unwrap().clone();
    match id {
        0..=10 => {
            let i = id as usize;
            let mut gg = g.lock().unwrap();
            match gg.toggle(i + 1) {
                Some(on) => { drop(gg); set_status(&format!("{}: {}", CHEAT_NAMES[i], if on { "ACTIVADO" } else { "desactivado" }), if on { C_GREEN } else { C_TEXT_MUTED }); }
                None => { drop(gg); set_status("Juego no adjunto - apreta 'Adjuntar juego'", C_RED); }
            }
        }
        20 => { g.lock().unwrap().enable_all(); set_status("Todos los cheats activados", C_GREEN); }
        21 => { g.lock().unwrap().disable_all(); set_status("Todos los cheats desactivados", C_TEXT_MUTED); }
        22 => { set_status("Buscando tlou-ii.exe...", C_TEXT_MUTED); spawn_connect(); }
        _ => {}
    }
}
fn spawn_connect() {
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
        0x0014 => 1, // WM_ERASEBKGND (sin parpadeo)
        0x0200 => { // WM_MOUSEMOVE
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let id = id_at(x, y);
            let old = ui().hot.swap(id, Ordering::Relaxed);
            if old != id {
                if let Some(r) = rect_of(old) { invalidate_rect(r); }
                if let Some(r) = rect_of(id) { invalidate_rect(r); }
                let ev = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                unsafe { TrackMouseEvent(&ev as *const TRACKMOUSEEVENT as *mut TRACKMOUSEEVENT); }
            }
            0
        }
        0x0003 => { ui().press.store(id_at((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32), Ordering::Relaxed); if let Some(r) = rect_of(ui().press.load(Ordering::Relaxed)) { invalidate_rect(r); } 0 } // WM_LBUTTONDOWN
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
            let old = ui().hot.swap(-1, Ordering::Relaxed);
            if let Some(r) = rect_of(old) { invalidate_rect(r); }
            0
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
        0x0100 => { // WM_KEYDOWN
            if wp == 0x2B { unsafe { DestroyWindow(h); } } // Escape
            0
        }
        _ if msg == WM_APP_CONNECT => { // conexion terminada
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

        let mk = |hgt: i32, weight: i32| -> HFONT {
            CreateFontW(-hgt, 0, 0, 0, weight, 0, 0, 0, 0, 0, 0, 5, 0, w("Segoe UI").as_ptr())
        };
        let _ = FONTS.set(Fonts { title: mk(17, 700) as usize, sub: mk(12, 400) as usize, body: mk(14, 500) as usize, action: mk(13, 600) as usize, small: mk(12, 400) as usize });

        spawn_connect();

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0 as HWND, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
