use core::arch::asm;

pub unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    unsafe {
        asm!(
            "in al, dx",
            out("al") val,
            in("dx") port,
            options(nomem, nostack, preserves_flags),
        );
    }
    val
}

pub unsafe fn outb(port: u16, value: u8) {
    unsafe {
        asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nomem, nostack, preserves_flags),
        );
    }
}

pub unsafe fn outl(port: u16, value: u32) {
    unsafe {
        asm!(
            "out dx, eax",
            in("dx") port,
            in("eax") value,
            options(nomem, nostack, preserves_flags)
        );
    }
}

pub fn read_cs() -> u16 {
    let cs: u16;
    unsafe {
        asm!(
            "mov {0:x}, cs", out(reg) cs, options(nomem, nostack, preserves_flags)
        );
    }
    cs
}

pub fn read_cr2() -> u64 {
    let cr2: u64;
    unsafe {
        asm!(
            "mov {0}, cr2", out(reg) cr2, options(nomem, nostack, preserves_flags)
        )
    }
    cr2
}
