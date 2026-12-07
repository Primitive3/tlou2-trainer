// =====================================================================
//  TLOU2 TRAINER - The Last of Us Part II Remastered v1.6.10721.0105
//  GUI Win32 nativa, sin crates, sin Cheat Engine
//  rustc --edition 2021 main.rs -o TLOU2Trainer.exe
// =====================================================================
use std::mem;

pub mod trampolines;
pub mod ui;
use trampolines::GROUPS;

// ================= FFI kernel32 =================
pub type HANDLE = isize;
const TH32CS_SNAPPROCESS: u32 = 0x2;
const TH32CS_SNAPMODULE: u32 = 0x8;
const PROCESS_ALL_ACCESS: u32 = 0x1F0FFF;
const MEM_COMMIT_RESERVE: u32 = 0x3000;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;

#[link(name = "kernel32")]
extern "C" {
    pub fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    pub fn Process32FirstW(h: HANDLE, pe: *mut PROCESSENTRY32W) -> i32;
    pub fn Process32NextW(h: HANDLE, pe: *mut PROCESSENTRY32W) -> i32;
    pub fn Module32FirstW(h: HANDLE, me: *mut MODULEENTRY32W) -> i32;
    pub fn Module32NextW(h: HANDLE, me: *mut MODULEENTRY32W) -> i32;
    pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
    pub fn ReadProcessMemory(h: HANDLE, src: *const u8, dst: *mut u8, size: usize, read: *mut usize) -> i32;
    pub fn WriteProcessMemory(h: HANDLE, dst: *mut u8, src: *const u8, size: usize, written: *mut usize) -> i32;
    pub fn VirtualAllocEx(h: HANDLE, addr: *mut u8, size: usize, alloc: u32, protect: u32) -> *mut u8;
    pub fn CloseHandle(h: HANDLE) -> i32;
}

#[repr(C)]
pub struct PROCESSENTRY32W {
    pub dw_size: u32,
    pub cnt_usage: u32,
    pub th32_process_id: u32,
    pub _pad: u32,
    pub th32_default_heap_id: usize,
    pub th32_module_id: u32,
    pub cnt_threads: u32,
    pub th32_parent_process_id: u32,
    pub pc_pri_class_base: i32,
    pub dw_flags: u32,
    pub sz_exe_file: [u16; 260],
}

#[repr(C)]
pub struct MODULEENTRY32W {
    pub dw_size: u32,
    pub th32_module_id: u32,
    pub th32_process_id: u32,
    pub glblcnt_usage: u32,
    pub proccnt_usage: u32,
    pub _pad: u32,
    pub mod_base_addr: *mut u8,
    pub mod_base_size: u32,
    pub h_module: *mut u8,
    pub sz_module: [u16; 256],
    pub sz_exe_path: [u16; 260],
}

pub fn wide_str(a: &[u16]) -> String {
    let mut n = 0;
    while n < a.len() && a[n] != 0 { n += 1; }
    String::from_utf16_lossy(&a[..n])
}

// ================= busqueda de proceso/modulo =================
fn find_process(name: &str) -> Option<u32> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == -1 { return None; }
        let mut pe: PROCESSENTRY32W = mem::zeroed();
        pe.dw_size = mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut pid = None;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                if wide_str(&pe.sz_exe_file).to_lowercase() == name {
                    pid = Some(pe.th32_process_id);
                    break;
                }
                pe.dw_size = mem::size_of::<PROCESSENTRY32W>() as u32;
                if Process32NextW(snap, &mut pe) == 0 { break; }
            }
        }
        CloseHandle(snap);
        pid
    }
}

fn find_module(pid: u32, name: &str) -> Option<(usize, usize)> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, pid);
        if snap == -1 { return None; }
        let mut me: MODULEENTRY32W = mem::zeroed();
        me.dw_size = mem::size_of::<MODULEENTRY32W>() as u32;
        let mut found = None;
        if Module32FirstW(snap, &mut me) != 0 {
            loop {
                let path = wide_str(&me.sz_exe_path).to_lowercase();
                if path.ends_with(name) {
                    found = Some((me.mod_base_addr as usize, me.mod_base_size as usize));
                    break;
                }
                me.dw_size = mem::size_of::<MODULEENTRY32W>() as u32;
                if Module32NextW(snap, &mut me) == 0 { break; }
            }
        }
        CloseHandle(snap);
        found
    }
}

// ================= scan AOB (direcciones ABSOLUTAS) =================
fn scan(p: HANDLE, base: usize, size: usize, pats: &[(&[u8], &[u8])]) -> Vec<Option<usize>> {
    let mut results: Vec<Option<usize>> = vec![None; pats.len()];
    let mut done = 0;
    let max_len = pats.iter().map(|(b, _)| b.len()).max().unwrap_or(0);
    let window = 1usize << 22;
    let mut buf = vec![0u8; window];
    let mut start = 0usize;
    loop {
        if start >= size { break; }
        let w = if size - start < window { size - start } else { window };
        let mut rd = 0usize;
        if unsafe { ReadProcessMemory(p, (base + start) as *const u8, buf.as_mut_ptr(), w, &mut rd) } == 0 || rd == 0 { break; }
        for k in 0..pats.len() {
            if results[k].is_some() { continue; }
            let (pat, mask) = pats[k];
            if pat.len() > rd { continue; }
            for i in 0..=(rd - pat.len()) {
                let mut ok = true;
                for j in 0..pat.len() {
                    if mask[j] != 0 && buf[i + j] != pat[j] { ok = false; break; }
                }
                if ok {
                    results[k] = Some(base + start + i);
                    done += 1;
                    break;
                }
            }
        }
        if done == pats.len() { break; }
        if start + w >= size { break; }
        start += w - (max_len - 1);
    }
    results
}

// ================= memoria del juego =================
fn rp(p: HANDLE, addr: usize, out: &mut [u8]) -> bool {
    let mut rd = 0usize;
    unsafe { ReadProcessMemory(p, addr as *const u8, out.as_mut_ptr(), out.len(), &mut rd) != 0 && rd == out.len() }
}
fn wp(p: HANDLE, addr: usize, data: &[u8]) -> bool {
    let mut wr = 0usize;
    unsafe { WriteProcessMemory(p, addr as *mut u8, data.as_ptr(), data.len(), &mut wr) != 0 && wr == data.len() }
}

fn alloc_near(p: HANDLE, near: usize) -> Option<usize> {
    let offs: [i64; 7] = [0, -0x100000, 0x100000, -0x400000, 0x400000, -0x10000000, 0x10000000];
    for o in offs {
        let want = ((near as i64) + o) & !0xFFFFi64;
        let r = unsafe { VirtualAllocEx(p, want as *mut u8, 0x1000, MEM_COMMIT_RESERVE, PAGE_EXECUTE_READWRITE) };
        if !r.is_null() { return Some(r as usize); }
    }
    None
}

fn rel32_ok(v: i64) -> bool { v >= -(1i64 << 31) && v <= (1i64 << 31) - 1 }

// ================= estado =================
pub struct HookRt { pub hit: usize, pub replace_len: usize, pub orig: Vec<u8> }
pub struct GroupRt { pub enabled: bool, pub region: usize, pub hooks: Vec<HookRt> }
pub struct PatchRt { pub enabled: bool, pub hit: usize, pub orig: Vec<u8> }

static PAT_STAMINA: &[u8] = &[0xC5, 0xFA, 0x5C, 0xD1, 0xC5, 0xCA, 0x5F, 0xDA, 0xC5, 0xFA, 0x11, 0x9F, 0xE0, 0x00, 0x00, 0x00];
static PAT_RELOAD: &[u8] = &[0x83, 0xE8, 0x01, 0x48, 0x89, 0xAC, 0x24, 0xC8, 0x00, 0x00, 0x00, 0xBD, 0x00, 0x00, 0x00, 0x00, 0x66, 0x0F, 0x48, 0xC5, 0x66, 0x89, 0x83, 0x20, 0x0B, 0x00, 0x00, 0x66, 0x85, 0xC0];
static PAT_SWING: &[u8] = &[0x80, 0x3D, 0x58, 0xD8, 0x8C, 0x03, 0x00, 0x0F, 0x85, 0x17, 0x02, 0x00, 0x00, 0x83, 0x3D, 0x4C, 0xD8, 0x8C, 0x03, 0x00];
static PAT_SWING2: &[u8] = &[0x80, 0x3D, 0xB4, 0x26, 0x49, 0x03, 0x00, 0x75, 0x12, 0x83, 0x3D, 0xAC, 0x26, 0x49, 0x03, 0x00];
static PAT_RECOIL: &[u8] = &[0x80, 0xB8, 0x80, 0x00, 0x00, 0x00, 0x00, 0x0F, 0x84, 0x28, 0x02, 0x00, 0x00, 0x49, 0x8B, 0x06, 0x49, 0x8B, 0xCE, 0xFF, 0x90, 0x40, 0x0D, 0x00, 0x00, 0x48, 0x8B, 0xC8];
static FIX_STAMINA: &[u8] = &[0xF3, 0x0F, 0x10, 0xD0];
static FIX_RELOAD: &[u8] = &[0x83, 0xE8, 0x00];
struct PatchDef { name: &'static str, pat: &'static [u8], len: usize, byte_mode: bool, fixed: &'static [u8] }
pub static PATCHES: &[PatchDef] = &[
    PatchDef { name: "Stamina", pat: PAT_STAMINA, len: 4, byte_mode: false, fixed: FIX_STAMINA },
    PatchDef { name: "Reload",  pat: PAT_RELOAD,  len: 3, byte_mode: false, fixed: FIX_RELOAD },
    PatchDef { name: "Swing",   pat: PAT_SWING,   len: 7, byte_mode: true,  fixed: &[] },
    PatchDef { name: "Swing2",  pat: PAT_SWING2,  len: 7, byte_mode: true,  fixed: &[] },
    PatchDef { name: "Recoil",  pat: PAT_RECOIL,  len: 7, byte_mode: true,  fixed: &[] },
];

pub static CHEAT_NAMES: [&str; 11] = ["Salud infinita", "Estamina infinita", "Oxigeno infinito", "Municion sin recarga",
    "Lanzallamas sin recarga", "Items/mun/puntos infinitos", "Durabilidad de armas inf.",
    "Sin sway de arma", "Armas precisas", "Sin retroceso", "Fuego rapido"];

pub struct Game {
    pub handle: isize,
    pub base: usize,
    pub size: usize,
    pub hits: Vec<Option<usize>>,
    pub ghook_off: Vec<usize>,
    pub phits: Vec<usize>,
    pub grt: Vec<GroupRt>,
    pub prt: Vec<PatchRt>,
    pub connected: bool,
}

impl Game {
    pub fn new() -> Game {
        Game { handle: -1, base: 0, size: 0, hits: Vec::new(), ghook_off: Vec::new(), phits: Vec::new(),
               grt: Vec::new(), prt: Vec::new(), connected: false }
    }
    // buscar proceso + modulo + abrir + scannear. true si todo OK.
    pub fn connect(&mut self) -> bool {
        let pid = match find_process("tlou-ii.exe") { Some(p) => p, None => return false };
        let (base, size) = match find_module(pid, "tlou-ii.exe") { Some(b) => b, None => return false };
        let p = unsafe { OpenProcess(PROCESS_ALL_ACCESS, 0, pid) };
        if p == -1 || p == 0 { return false; }
        self.handle = p;
        self.base = base;
        self.size = size;
        // patrones: hooks de todos los grupos + parches
        let mut owned: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        self.ghook_off.clear();
        for g in GROUPS {
            self.ghook_off.push(owned.len());
            for h in g.hooks.iter() { owned.push((h.aob.to_vec(), h.mask.to_vec())); }
        }
        for pd in PATCHES { owned.push((pd.pat.to_vec(), vec![0xFFu8; pd.pat.len()])); }
        let pat_list: Vec<(&[u8], &[u8])> = owned.iter().map(|(b, m)| (b.as_slice(), m.as_slice())).collect();
        self.hits = scan(p, base, size, &pat_list);
        let npat = owned.len();
        if self.hits.iter().any(|h| h.is_none()) { return false; }
        self.phits = ((npat - PATCHES.len())..npat).map(|i| self.hits[i].unwrap()).collect();
        self.grt = GROUPS.iter().map(|_| GroupRt { enabled: false, region: 0, hooks: Vec::new() }).collect();
        self.prt = PATCHES.iter().map(|_| PatchRt { enabled: false, hit: 0, orig: Vec::new() }).collect();
        self.connected = true;
        true
    }

    pub fn enable_group(&mut self, gi: usize) -> Result<(), String> {
        if !self.connected { return Err("sin juego".into()); }
        let g = &GROUPS[gi];
        if self.grt[gi].enabled { return Ok(()); }
        let mut region = self.grt[gi].region;
        if region == 0 {
            let first = self.hits[self.ghook_off[gi]].unwrap();
            region = alloc_near(self.handle, first).ok_or_else(|| "VirtualAllocEx fallo".to_string())?;
            self.grt[gi].region = region;
        }
        self.grt[gi].hooks.clear();
        let mut base = 0usize;
        for (hi, h) in g.hooks.iter().enumerate() {
            let hit = self.hits[self.ghook_off[gi] + hi].unwrap();
            let c = h.custom.len();
            let m = h.moved_len as usize;
            let rl = h.replace_len as usize;
            let mut orig = vec![0u8; rl];
            if !rp(self.handle, hit, &mut orig) { return Err(format!("read en {} fallo", h.name)); }
            if !wp(self.handle, region + base, h.custom) { return Err(format!("write custom en {} fallo", h.name)); }
            if m > 0 && !wp(self.handle, region + base + c, &orig) { return Err(format!("write moved en {} fallo", h.name)); }
            let jr = region + base + c + m;
            let rel = (hit + rl) as i64 - (jr + 5) as i64;
            if !rel32_ok(rel) { return Err(format!("rel32 fuera de rango en {}", h.name)); }
            let mut jb = vec![0xE9u8];
            jb.extend_from_slice(&(rel as i32).to_le_bytes());
            if !wp(self.handle, jr, &jb) { return Err(format!("write jmpret en {} fallo", h.name)); }
            let rel2 = (region + base) as i64 - (hit + 5) as i64;
            if !rel32_ok(rel2) { return Err(format!("rel32 hook fuera de rango en {}", h.name)); }
            let mut hb = vec![0xE9u8];
            hb.extend_from_slice(&(rel2 as i32).to_le_bytes());
            for _ in 0..(rl - 5) { hb.push(0x90); }
            if !wp(self.handle, hit, &hb) { return Err(format!("write hook en {} fallo", h.name)); }
            self.grt[gi].hooks.push(HookRt { hit, replace_len: rl, orig });
            base += c + m + 5;
        }
        self.grt[gi].enabled = true;
        Ok(())
    }
    pub fn disable_group(&mut self, gi: usize) {
        if !self.connected { return; }
        for hk in &self.grt[gi].hooks { wp(self.handle, hk.hit, &hk.orig); }
        self.grt[gi].enabled = false;
    }
    pub fn enable_patch(&mut self, pi: usize) -> Result<(), String> {
        if !self.connected { return Err("sin juego".into()); }
        if self.prt[pi].enabled { return Ok(()); }
        let pd = &PATCHES[pi];
        let phit = self.phits[pi];
        let mut orig = vec![0u8; pd.len];
        if !rp(self.handle, phit, &mut orig) { return Err(format!("read patch {} fallo", pd.name)); }
        let nb = if pd.byte_mode { let mut b = orig.clone(); b[6] = 0x01; b } else { pd.fixed.to_vec() };
        if !wp(self.handle, phit, &nb) { return Err(format!("write patch {} fallo", pd.name)); }
        self.prt[pi].hit = phit;
        self.prt[pi].orig = orig;
        self.prt[pi].enabled = true;
        Ok(())
    }
    pub fn disable_patch(&mut self, pi: usize) {
        if !self.connected { return; }
        if self.prt[pi].enabled && !self.prt[pi].orig.is_empty() { wp(self.handle, self.prt[pi].hit, &self.prt[pi].orig); }
        self.prt[pi].enabled = false;
    }
    pub fn state(&self, i: usize) -> bool {
        if !self.connected { return false; }
        match i {
            1 => self.grt[0].enabled, 2 => self.prt[0].enabled, 3 => self.grt[1].enabled, 4 => self.prt[1].enabled,
            5 => self.grt[2].enabled, 6 => self.grt[3].enabled, 7 => self.grt[4].enabled,
            8 => self.prt[2].enabled && self.prt[3].enabled, 9 => self.grt[5].enabled, 10 => self.prt[4].enabled,
            11 => self.grt[6].enabled,
            _ => false,
        }
    }
    // devuelve el estado nuevo (true=activado) o None si fallo
    pub fn toggle(&mut self, i: usize) -> Option<bool> {
        if !self.connected { return None; }
        let on = self.state(i);
        let r = match i {
            1 => self.toggle_group(0, on), 2 => self.toggle_patch(0, on), 3 => self.toggle_group(1, on),
            4 => self.toggle_patch(1, on), 5 => self.toggle_group(2, on), 6 => self.toggle_group(3, on),
            7 => self.toggle_group(4, on), 8 => { let a = self.toggle_patch(2, on); let b = self.toggle_patch(3, on); a && b }
            9 => self.toggle_group(5, on), 10 => self.toggle_patch(4, on), 11 => self.toggle_group(6, on),
            _ => return None,
        };
        Some(!on)
    }
    fn toggle_group(&mut self, gi: usize, on: bool) -> bool {
        if on { self.disable_group(gi); true } else { self.enable_group(gi).is_ok() }
    }
    fn toggle_patch(&mut self, pi: usize, on: bool) -> bool {
        if on { self.disable_patch(pi); true } else { self.enable_patch(pi).is_ok() }
    }
    pub fn enable_all(&mut self) {
        for gi in 0..GROUPS.len() { let _ = self.enable_group(gi); }
        for pi in 0..PATCHES.len() { let _ = self.enable_patch(pi); }
    }
    pub fn disable_all(&mut self) {
        for gi in 0..GROUPS.len() { self.disable_group(gi); }
        for pi in 0..PATCHES.len() { self.disable_patch(pi); }
    }
}

fn main() {
    ui::run();
}
