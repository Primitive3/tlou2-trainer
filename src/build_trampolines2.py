# -*- coding: utf-8 -*-
# Codegen v2: regiones compartidas por grupo + disp rip relativo a la posicion real.
from keystone import *
from capstone import *
import struct
NL = chr(10)
AP = chr(39)   # apostrofo (rust lifetime)
ks = Ks(KS_ARCH_X86, KS_MODE_64)
cs = Cs(CS_ARCH_X86, CS_MODE_64)
GLOBAL_OFF = 0x800

def A(s):
    enc, _ = ks.asm(s)
    return bytes(enc)

def rip_at(base, instr_len):
    # disp32 para que [rip+disp] apunte a region+GLOBAL_OFF desde la posicion base (fin de la instruccion)
    return GLOBAL_OFF - (base + instr_len)

def rip_instr(tpl, base):
    b = A(tpl)
    d = rip_at(base, len(b))
    return b[:-4] + struct.pack('<i', d)

def pat(s):
    b = []; m = []
    for tok in s.split():
        if tok == '*':
            b.append(0x00); m.append(0x00)
        else:
            b.append(int(tok, 16)); m.append(0xFF)
    return bytes(b), bytes(m)

def guard(base, cmp_reg, force_asm):
    cmp_b = rip_instr('cmp qword ptr [rip+0], ' + cmp_reg, base)
    assert len(cmp_b) == 7, (cmp_reg, cmp_b.hex())
    force_b = A(force_asm)
    jne = bytes([0x75, len(force_b) & 0xFF])
    return cmp_b + jne + force_b

groups = []  # (nombre_grupo, [hooks])
def add_group(gname, hooks):
    groups.append((gname, hooks))

# ===== Grupo Health (global compartido Healthfilter) =====
h_id = dict(name='HealthfilterID', sig='C5 CA 2A 71 40 C5 F8 29 7C 24 30', replace_len=5, moved_len=5,
            custom=lambda base: rip_instr('mov qword ptr [rip+0], rcx', base))
h_1 = dict(name='Health', sig='8B 59 40 FF 90 C8 00 00 00 8B F0 3B D8', replace_len=9, moved_len=9,
            custom=lambda base: guard(base, 'rcx', 'mov dword ptr [rcx+0x40], 0x3e7'))
h_2 = dict(name='Health2', sig='89 4B 40 C5 F2 2A C8 C5 EA 5C C1 C5 CA 5F C0', replace_len=7, moved_len=7,
            custom=lambda base: guard(base, 'rbx', 'mov ecx, [rbx+0x40]'))
add_group('Health', [h_id, h_1, h_2])

# ===== Grupo Oxygen =====
h = dict(name='Oxygen', sig='C5 FA 10 81 00 04 00 00 C3 CC CC CC CC CC CC CC C5 F8 10 81 D0 03 00 00', replace_len=8, moved_len=8,
         custom=lambda base: A('mov dword ptr [rcx+0x400], 0x40400000'))
add_group('Oxygen', [h])

# ===== Grupo Flame (global compartido Reloadfilter) =====
h_id = dict(name='ReloadfilterID', sig='66 44 39 B7 20 0B 00 00 0F * * * * * 44 38 B7 22 0B 00 00', replace_len=8, moved_len=8,
            custom=lambda base: rip_instr('mov qword ptr [rip+0], rdi', base))
h_fl = dict(name='Flamethrower', sig='41 0F BF 9F 20 0B 00 00 48 8D 54 24 70 49 8B CF', replace_len=8, moved_len=8,
            custom=lambda base: guard(base, 'r15', 'mov word ptr [r15+0xb20], 0x64'))
add_group('Flame', [h_id, h_fl])

# ===== Grupo Items =====
h = dict(name='Items', sig='89 46 10 45 84 C9 0F * * * * * 48 8B 47 10 48 85 C0', replace_len=6, moved_len=6,
         custom=lambda base: A('mov eax, [rsi+0x10]'))
add_group('Items', [h])

# ===== Grupo Dur (global compartido Durability) =====
def dur_id(base):
    b1 = rip_instr('mov qword ptr [rip+0], rax', base)
    b2 = A('fld dword ptr [rax+0x994]')
    b3 = A('fstp dword ptr [rax+0x990]')
    return b1 + b2 + b3
h_id = dict(name='DurabilityID', sig='48 63 80 90 09 00 00 48 89 03 48 8B C3 48 83 C4 * 5B C3', replace_len=7, moved_len=7, custom=dur_id)
h_d2 = dict(name='Durability2', sig='89 81 90 09 00 00 48 8B 89 40 08 00 00 E8 * * * * 48 8B 98 A0 01 00 00 48 85 DB', replace_len=7, moved_len=7,
            custom=lambda base: guard(base, 'rcx', 'mov eax, [rcx+0x990]'))
add_group('Dur', [h_id, h_d2])

# ===== Grupo Acc (global Accuracy = float 0) =====
def acc(base):
    b1 = A('vmovss xmm1, [rdi+0xd8]')
    b2 = rip_instr('movss xmm1, [rip+0]', base + len(b1))
    return b1 + b2
h = dict(name='AccuracyID', sig='C5 FA 10 8F D8 00 00 00 C5 C8 57 F6 C5 F2 59 C6', replace_len=8, moved_len=0, custom=acc)
add_group('Acc', [h])

# ===== Grupo Rate (global Ratefire = float 0) =====
def rate(base):
    b1 = A('vmovss xmm0, [rbx+0xb0]')
    b2 = rip_instr('movss xmm0, [rip+0]', base + len(b1))
    return b1 + b2
h = dict(name='RatefireID', sig='C5 FA 10 83 B0 00 00 00 * * * * * * * * B0 00 00 00 C5 FA 10 8B 80 00 00 00', replace_len=8, moved_len=0, custom=rate)
add_group('Rate', [h])

# ===== verificacion =====
from capstone.x86 import X86_OP_MEM, X86_REG_RIP
cs.detail = True
print('=== VERIFICACION ===')
all_hooks = []
ok = True
for gname, hooks in groups:
    base = 0
    for h in hooks:
        aob, mask = pat(h['sig'])
        custom = h['custom'](base)
        ins = list(cs.disasm(custom, 0x140000000 + base))
        dis = ' ; '.join((i.mnemonic + ' ' + i.op_str) for i in ins)
        nrip = 0
        for i in ins:
            for op in i.operands:
                if op.type == X86_OP_MEM and op.mem.base == X86_REG_RIP:
                    nrip += 1
                    target = i.address + i.size + op.mem.disp
                    if target != 0x140000000 + GLOBAL_OFF:
                        print('  !! RIP MAL en ' + h['name'] + ': target=' + hex(target))
                        ok = False
        print('%-6s %-14s base=%2d C=%2d mv=%d rip=%d | %s' % (gname, h['name'], base, len(custom), h['moved_len'], nrip, dis))
        h['aob'] = aob; h['mask'] = mask; h['custom'] = custom
        all_hooks.append((gname, h, base))
        base += len(custom) + h['moved_len'] + 5
    print('   region %s: %d bytes de codigo (limite %d)' % (gname, base, GLOBAL_OFF))
    assert base <= GLOBAL_OFF, gname
assert ok, 'huborips mal'
print('TODO OK: rip targets = region+0x800 en todos los hooks')
print()

# ===== emitir Rust =====
def ra(name, data):
    lines = []
    for i in range(0, len(data), 16):
        lines.append('    ' + ' '.join('0x%02X,' % b for b in data[i:i+16]))
    return 'pub static ' + name + ': &[u8] = &[' + NL + NL.join(lines) + NL + '];'

out = ['// GENERADO por build_trampolines2.py - no editar a mano',
       '// trampolines trainer TLOU2 (tlou-ii.exe v1.6.10721.0105)',
       '// layout region: [hook0 custom][hook0 moved][E9 ret]...[global en 0x800]', '']
SQ = AP + 'static'
idx = 0
group_lines = []
for gname, hooks in groups:
    hl = []
    for h in hooks:
        out.append(ra('HOOK_%d_AOB' % idx, h['aob']))
        out.append(ra('HOOK_%d_MASK' % idx, h['mask']))
        out.append(ra('HOOK_%d_CODE' % idx, h['custom']))
        hl.append('        HookSpec { name: "' + h['name'] + '", aob: HOOK_%d_AOB, mask: HOOK_%d_MASK, custom: HOOK_%d_CODE, replace_len: %d, moved_len: %d },' % (idx, idx, idx, h['replace_len'], h['moved_len']))
        idx += 1
    out.append('')
    block = 'pub static GROUP_' + gname + '_HOOKS: &[HookSpec] = &[' + NL
    for j, line in enumerate(hl):
        block += line + (NL if j < len(hl) - 1 else '')
    block += NL + '];'
    out.append(block)
    out.append('')
    group_lines.append('        GroupSpec { name: "' + gname + '", hooks: GROUP_' + gname + '_HOOKS },')

out.append('pub struct HookSpec { pub name: &' + SQ + ' str, pub aob: &' + SQ + ' [u8], pub mask: &' + SQ + ' [u8], pub custom: &' + SQ + ' [u8], pub replace_len: u32, pub moved_len: u32 }')
out.append('pub struct GroupSpec { pub name: &' + SQ + ' str, pub hooks: &' + SQ + ' [HookSpec] }')
out.append('')
out.append('pub static GROUPS: &[GroupSpec] = &[')
out.append(NL.join(group_lines))
out.append('];')

io_txt = NL.join(out)
import io
io.open('C:/Users/PC/AppData/Local/Temp/opencode/tlou2cheat/trampolines.rs', 'w', encoding='utf-8').write(io_txt)
print()
print('=== EMITIDO trampolines.rs', len(io_txt), 'bytes,', len(groups), 'grupos,', idx, 'hooks ===')
