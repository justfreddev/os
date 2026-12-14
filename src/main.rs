#![no_std]
#![no_main]

mod port;
mod serial_port;
mod vga_buffer;

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    serial_println!("Hello world but serial! 2 + 2 = {}", 2 + 2);
    println!("Hello world{}", "!");
    panic!("PANIC PANIC PANIC!!!");
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {
    }
}
