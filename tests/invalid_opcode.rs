#![no_std]
#![no_main]

#![feature(custom_test_frameworks)]
#![test_runner(test_runner)]
#![reexport_test_harness_main = "test_main"]

use os::test_runner;
use core::panic::PanicInfo;
use os::{ QemuExitCode, exit_qemu, serial_print, serial_println };

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    serial_println!("[ok]");
    exit_qemu(QemuExitCode::Success);
    loop {
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    os::init();
    invalid_opcode_should_fail();
    serial_println!("[test did not panic]");
    exit_qemu(QemuExitCode::Failed);
    loop {
    }
}

fn invalid_opcode_should_fail() {
    serial_print!("invalid_opcode::invalid_opcode_should_fail...\t");
    unsafe { core::arch::asm!("ud2", options(nomem, nostack)) }
}
