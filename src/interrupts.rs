use lazy_static::lazy_static;
use crate::{ gdt, idt::{ InterruptDescriptorTable, InterruptStackFrame }, port::read_cr2, println };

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

#[test_case]
fn test_breakpoint_exception() {
    unsafe { core::arch::asm!("int3", options(nomem, nostack)) }
}
