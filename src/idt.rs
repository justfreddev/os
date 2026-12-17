use core::arch::asm;
use core::marker::PhantomData;
use core::mem;

use crate::instructions::read_cs;

// Size checks because the CPU is picky and needs exact sizes
const _: () = assert!(mem::size_of::<InterruptEntry64<HandlerFunc>>() == 16);
const _: () = assert!(mem::size_of::<InterruptDescriptorTable>() == 4096);
const _: () = assert!(mem::size_of::<DescriptorTablePointer>() == 10);
const _: () = assert!(core::mem::size_of::<InterruptStackFrame>() == 40);

pub type HandlerFunc = extern "x86-interrupt" fn(InterruptStackFrame);
pub type HandlerFuncWithErrCode = extern "x86-interrupt" fn(InterruptStackFrame, u64);
pub type DivergingHandlerFunc = extern "x86-interrupt" fn(InterruptStackFrame) -> !;
pub type DivergingHandlerFuncWithErrCode = extern "x86-interrupt" fn(InterruptStackFrame, u64) -> !;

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
pub struct InterruptEntry64<F> {
    offset_low: u16, // offset bits 0..15
    selector: u16, // a code segment selector in GDT or LDT
    ist: u8, // bits 0..2 holds Interrupt Stack Table offset, rest of bits zero
    type_attributes: u8, // gate type, dpl, and p fields
    offset_middle: u16, // offset bits 16..31
    offset_high: u32, // offset bits 32..63
    _zero: u32, // reserved
    _phantom: PhantomData<F>,
}

impl<F> InterruptEntry64<F> {
    const fn missing() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            type_attributes: 0,
            offset_middle: 0,
            offset_high: 0,
            _zero: 0,
            _phantom: PhantomData,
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

    pub unsafe fn set_stack_index(&mut self, stack_index: u16) -> &mut Self {
        assert!(stack_index < 7, "IST index must be between 0 and 6");
        self.ist = (stack_index + 1) as u8;
        self
    }
}

impl InterruptEntry64<HandlerFunc> {
    pub fn set_handler(&mut self, handler: HandlerFunc) -> &mut Self {
        let addr = handler as usize as u64;
        self.set_handler_addr(addr)
    }
}

impl InterruptEntry64<HandlerFuncWithErrCode> {
    pub fn set_handler(&mut self, handler: HandlerFuncWithErrCode) -> &mut Self {
        let addr = handler as usize as u64;
        self.set_handler_addr(addr)
    }
}

impl InterruptEntry64<DivergingHandlerFuncWithErrCode> {
    pub fn set_handler(&mut self, handler: DivergingHandlerFuncWithErrCode) -> &mut Self {
        let addr = handler as usize as u64;
        self.set_handler_addr(addr)
    }
}

#[repr(C)]
pub struct InterruptDescriptorTable {
    pub divide_error: InterruptEntry64<HandlerFunc>,
    pub debug: InterruptEntry64<HandlerFunc>,
    pub non_maskable_interrupt: InterruptEntry64<HandlerFunc>,
    pub breakpoint: InterruptEntry64<HandlerFunc>,
    pub overflow: InterruptEntry64<HandlerFunc>,
    pub bound_range_exceeded: InterruptEntry64<HandlerFunc>,
    pub invalid_opcode: InterruptEntry64<HandlerFunc>,
    pub device_not_available: InterruptEntry64<HandlerFunc>,
    pub double_fault: InterruptEntry64<DivergingHandlerFuncWithErrCode>,
    coprocessor_segment_overrun: InterruptEntry64<HandlerFunc>,
    pub invalid_tss: InterruptEntry64<HandlerFuncWithErrCode>,
    pub segment_not_present: InterruptEntry64<HandlerFuncWithErrCode>,
    pub stack_segment_fault: InterruptEntry64<HandlerFuncWithErrCode>,
    pub general_protection_fault: InterruptEntry64<HandlerFuncWithErrCode>,
    pub page_fault: InterruptEntry64<HandlerFuncWithErrCode>,
    reserved_1: InterruptEntry64<HandlerFunc>,
    pub x87_floating_point: InterruptEntry64<HandlerFunc>,
    pub alignment_check: InterruptEntry64<HandlerFuncWithErrCode>,
    pub machine_check: InterruptEntry64<DivergingHandlerFunc>,
    pub simd_floating_point: InterruptEntry64<HandlerFunc>,
    pub virtualization: InterruptEntry64<HandlerFunc>,
    pub cp_protection_exception: InterruptEntry64<HandlerFuncWithErrCode>,
    reserved_2: [InterruptEntry64<HandlerFunc>; 6],
    pub hv_injection_exception: InterruptEntry64<HandlerFunc>,
    pub vmm_communication_exception: InterruptEntry64<HandlerFuncWithErrCode>,
    pub security_exception: InterruptEntry64<HandlerFuncWithErrCode>,
    reserved_3: InterruptEntry64<HandlerFunc>,
    pub interrupts: [InterruptEntry64<HandlerFunc>; 256 - 32],
}

impl InterruptDescriptorTable {
    pub const fn new() -> Self {
        Self {
            divide_error: InterruptEntry64::missing(),
            debug: InterruptEntry64::missing(),
            non_maskable_interrupt: InterruptEntry64::missing(),
            breakpoint: InterruptEntry64::missing(),
            overflow: InterruptEntry64::missing(),
            bound_range_exceeded: InterruptEntry64::missing(),
            invalid_opcode: InterruptEntry64::missing(),
            device_not_available: InterruptEntry64::missing(),
            double_fault: InterruptEntry64::missing(),
            coprocessor_segment_overrun: InterruptEntry64::missing(),
            invalid_tss: InterruptEntry64::missing(),
            segment_not_present: InterruptEntry64::missing(),
            stack_segment_fault: InterruptEntry64::missing(),
            general_protection_fault: InterruptEntry64::missing(),
            page_fault: InterruptEntry64::missing(),
            reserved_1: InterruptEntry64::missing(),
            x87_floating_point: InterruptEntry64::missing(),
            alignment_check: InterruptEntry64::missing(),
            machine_check: InterruptEntry64::missing(),
            simd_floating_point: InterruptEntry64::missing(),
            virtualization: InterruptEntry64::missing(),
            cp_protection_exception: InterruptEntry64::missing(),
            reserved_2: [InterruptEntry64::missing(); 6],
            hv_injection_exception: InterruptEntry64::missing(),
            vmm_communication_exception: InterruptEntry64::missing(),
            security_exception: InterruptEntry64::missing(),
            reserved_3: InterruptEntry64::missing(),
            interrupts: [InterruptEntry64::missing(); 256 - 32],
        }
    }

    pub fn load(&'static self) {
        let ptr = DescriptorTablePointer::new(self);
        unsafe { lidt(&ptr) }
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
