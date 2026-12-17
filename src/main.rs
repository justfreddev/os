#![no_std]
#![no_main]

#![feature(custom_test_frameworks)]
#![test_runner(os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use os::{ instructions::hlt_loop, println, serial_println };

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    serial_println!("Hello world but serial! 2 + 2 = {}", 2 + 2);
    println!("Hello world{}", "!");

    os::init();
    unsafe {
        core::arch::asm!("int3", options(nomem, nostack));
    }

    #[cfg(test)]
    test_main();

    hlt_loop()
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    serial_println!("{}", info);
    hlt_loop()
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    os::test_panic_handler(info)
}
