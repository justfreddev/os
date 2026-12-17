use lazy_static::lazy_static;
use pc_keyboard::{ layouts, DecodedKey, HandleControl, Keyboard, ScancodeSet1 };
use spin::Mutex;

use crate::{
    gdt,
    idt::{ InterruptDescriptorTable, InterruptStackFrame },
    instructions::{ are_enabled, disable, enable, read_cr2 },
    pic::{ self, PICS },
    port::inb,
    print,
    println,
};

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum InterruptIndex {
    Timer = pic::PIC1_OFFSET,
    Keyboard,
}

impl InterruptIndex {
    fn as_u8(&self) -> u8 {
        *self as u8
    }

    fn as_usize(self) -> usize {
        usize::from(self.as_u8())
    }
}

pub fn without_interrupts<F, R>(f: F) -> R where F: FnOnce() -> R {
    let are_interrupts_enabled = are_enabled();

    if are_interrupts_enabled {
        disable();
    }

    let ret = f();

    if are_interrupts_enabled {
        enable();
    }

    ret
}

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt.breakpoint.set_handler(breakpoint_handler);
        idt.divide_error.set_handler(divide_error_handler);
        idt.invalid_opcode.set_handler(invalid_opcode_handler);
        idt.general_protection_fault.set_handler(general_protection_fault_handler);
        idt.page_fault.set_handler(page_fault_handler);
        unsafe {
            idt.double_fault
                .set_handler(double_fault_handler)
                .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
        }
        idt.interrupts[InterruptIndex::Timer.as_usize() - 32].set_handler(timer_interrupt_handler);
        idt.interrupts[InterruptIndex::Keyboard.as_usize() - 32].set_handler(
            keyboard_interrupt_handler
        );
        idt
    };
}

pub fn init_idt() {
    IDT.load();
}

extern "x86-interrupt" fn double_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64
) -> ! {
    panic!("EXCEPTION: DOUBLE FAULT\nerror code: {:#x}\n{:#?}", error_code, stack_frame);
}

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: BREAKPOINT\n{:#?}", stack_frame);
}

extern "x86-interrupt" fn divide_error_handler(stack_frame: InterruptStackFrame) {
    panic!("EXCEPTION: DIVIDE ERROR\n{:#?}", stack_frame);
}

extern "x86-interrupt" fn invalid_opcode_handler(stack_frame: InterruptStackFrame) {
    panic!("EXCEPTION: INVALID OPCODE\n{:#?}", stack_frame);
}

extern "x86-interrupt" fn general_protection_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: u64
) {
    panic!(
        "EXCEPTION: GENERAL PROTECTION FAULT\nerror code: {:#x}\n{:#?}",
        error_code,
        stack_frame
    );
}

extern "x86-interrupt" fn page_fault_handler(stack_frame: InterruptStackFrame, error_code: u64) {
    let accessed_address = read_cr2();
    panic!(
        "EXCEPTION: PAGE FAULT\naccessed address: {:#x}\nerror code: {:#b}\n{:#?}",
        accessed_address,
        error_code,
        stack_frame
    );
}

extern "x86-interrupt" fn timer_interrupt_handler(_stack_frame: InterruptStackFrame) {
    print!(".");
    unsafe {
        PICS.lock().notify_end_of_interrupt(InterruptIndex::Timer.as_u8());
    }
}

extern "x86-interrupt" fn keyboard_interrupt_handler(_stack_frame: InterruptStackFrame) {
    static KEYBOARD: Mutex<Keyboard<layouts::Uk105Key, ScancodeSet1>> = Mutex::new(
        Keyboard::new(ScancodeSet1::new(), layouts::Uk105Key, HandleControl::Ignore)
    );

    let mut keyboard = KEYBOARD.lock();
    const KEYBOARD_DATA_PORT: u16 = 0x60;

    let scancode = unsafe { inb(KEYBOARD_DATA_PORT) };
    if let Ok(Some(key_event)) = keyboard.add_byte(scancode) {
        if let Some(key) = keyboard.process_keyevent(key_event) {
            match key {
                DecodedKey::Unicode(character) => print!("{}", character),
                DecodedKey::RawKey(key) => print!("{:?}", key),
            }
        }
    }

    unsafe {
        PICS.lock().notify_end_of_interrupt(InterruptIndex::Keyboard.as_u8());
    }
}

#[test_case]
fn test_breakpoint_exception() {
    unsafe { core::arch::asm!("int3", options(nomem, nostack)) }
}
