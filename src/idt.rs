use core::arch::asm;
use core::mem;

use crate::port::read_cs;

// Size checks because the CPU is picky and needs exact sizes
const _: () = assert!(mem::size_of::<InterruptEntry64>() == 16);
const _: () = assert!(mem::size_of::<InterruptDescriptorTable>() == 4096);
const _: () = assert!(mem::size_of::<DescriptorTablePointer>() == 10);
const _: () = assert!(core::mem::size_of::<InterruptStackFrame>() == 40);

pub type HandlerFunc = extern "x86-interrupt" fn(InterruptStackFrame);

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct InterruptStackFrame {
    ip: u64, // Instruction Pointer: where the CPU was when the interrupt hit
    cs: u64, // Code Segment: 16-bit value
    flags: u64, // CPU Flags: flags register, incl. the interrupts-enabled bit
    sp: u64, // Stack Pointer: the interrupted code's stack pointer
    ss: u64, // Stack Segment: 16-bit value
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct InterruptEntry64 {
    offset_low: u16, // offset bits 0..15
    selector: u16, // a code segment selector in GDT or LDT
    ist: u8, // bits 0..2 holds Interrupt Stack Table offset, rest of bits zero
    type_attributes: u8, // gate type, dpl, and p fields
    offset_middle: u16, // offset bits 16..31
    offset_high: u32, // offset bits 32..63
    _zero: u32, // reserved
}

impl InterruptEntry64 {
    const fn missing() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            type_attributes: 0,
            offset_middle: 0,
            offset_high: 0,
            _zero: 0,
        }
    }

    fn set_handler_addr(&mut self, addr: u64) -> &mut Self {
        const PRESENT: u8 = 1 << 7;
        const INTERRUPT_GATE: u8 = 0xe;
        self.offset_low = addr as u16;
        self.offset_middle = (addr >> 16) as u16;
        self.offset_high = (addr >> 32) as u32;
        self.selector = read_cs();
        self.type_attributes = PRESENT | INTERRUPT_GATE;
        self
    }
}

#[repr(C)]
pub struct InterruptDescriptorTable {
    table: [InterruptEntry64; 256],
}

impl InterruptDescriptorTable {
    pub const fn new() -> Self {
        Self {
            table: [InterruptEntry64::missing(); 256],
        }
    }

    pub fn load(&'static self) {
        let ptr = DescriptorTablePointer::new(self);
        unsafe { lidt(&ptr) }
    }

    pub fn set_handler(&mut self, table_index: u8, handler: HandlerFunc) -> &mut InterruptEntry64 {
        let addr = handler as usize as u64;
        self.table[table_index as usize].set_handler_addr(addr)
    }
}

#[repr(C, packed)]
struct DescriptorTablePointer {
    limit: u16,
    base: u64,
}

impl DescriptorTablePointer {
    pub fn new<T>(table: &'static T) -> Self {
        Self {
            limit: (mem::size_of::<T>() - 1) as u16,
            base: table as *const T as u64,
        }
    }
}

unsafe fn lidt(idt: &DescriptorTablePointer) {
    unsafe {
        asm!(
            "lidt [{}]", in(reg) idt, options(readonly, nostack, preserves_flags)
        );
    }
}
