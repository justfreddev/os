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
    general_protection_fault_should_fail();
    serial_println!("[test did not panic]");
    exit_qemu(QemuExitCode::Failed);
    loop {
    }
}

fn general_protection_fault_should_fail() {
    serial_print!("general_protection_fault::general_protection_fault_should_fail...\t");
    unsafe {
        core::ptr::read_volatile(0x8000_0000_0000_0000 as *const u8);
    }
}
