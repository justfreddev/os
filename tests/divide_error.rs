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
    divide_error_should_fail();
    serial_println!("[test did not panic]");
    exit_qemu(QemuExitCode::Failed);
    loop {
    }
}

fn divide_error_should_fail() {
    serial_print!("divide_error::divide_error_should_fail...\t");
    unsafe {
        core::arch::asm!(
            "xor ecx, ecx", // ecx = 0 (XOR-ing a register with itself zeroes it)
            "div ecx",      // divide edx:eax by ecx, which is 0 → divide error
            out("eax") _, out("ecx") _, out("edx") _,
            options(nomem, nostack),
        );
    }
}
