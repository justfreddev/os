use core::arch::asm;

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
        );
    }
    cr2
}

pub fn enable() {
    unsafe {
        asm!("sti", options(nostack, preserves_flags));
    }
}

pub fn disable() {
    unsafe {
        asm!("cli", options(nostack, preserves_flags));
    }
}

pub fn are_enabled() -> bool {
    const INTERRUPT_FLAG: u64 = 1 << 9;
    let flags: u64;
    unsafe {
        asm!("pushfq", "pop {0}", out(reg) flags, options(nomem, preserves_flags));
    }
    (flags & INTERRUPT_FLAG) != 0
}

pub fn hlt_loop() -> ! {
    unsafe {
        loop {
            asm!("hlt");
        }
    }
}
