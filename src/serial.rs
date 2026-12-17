use core::fmt;
use core::fmt::Write;

use lazy_static::lazy_static;
use spin::Mutex;

use crate::{ interrupts, port::{ inb, outb } };

const DATA: u16 = 0; // send/receive a byte (DLAB off)
const INTERRUPT_ENABLE: u16 = 1; // which events cause interrupts (DLAB off)
const FIFO_CONTROL: u16 = 2; // when writing
const LINE_CONTROL: u16 = 3; // data format + the DLAB bit
const MODEM_CONTROL: u16 = 4; // DTR, RTS, OUT1, OUT2, loopback
const LINE_STATUS: u16 = 5; // ready to send? data received?

// DLAB ENABLED:
const DIVISOR_LOW: u16 = 0; // same port as DATA, when DLAB is on
const DIVISOR_HIGH: u16 = 1; // same port as INTERRUPT_ENABLE, when DLAB is on

pub struct SerialPort {
    port: u16,
}

impl SerialPort {
    pub const unsafe fn new(port: u16) -> Self {
        Self { port }
    }

    pub fn init(&mut self) -> Result<(), ()> {
        unsafe {
            outb(self.port + INTERRUPT_ENABLE, 0x00); // Disable all interrupts
            outb(self.port + LINE_CONTROL, 0x80); // Enable DLAB (set baud rate divisor)
            outb(self.port + DIVISOR_LOW, 0x03); // Set divisor to 3 (lo byte) 38400 baud
            outb(self.port + DIVISOR_HIGH, 0x00); // Set divisor to 0 (hi byte)
            outb(self.port + LINE_CONTROL, 0x03); // 8 bits, no parity, one stop bit
            outb(self.port + FIFO_CONTROL, 0xc7); // Enable FIFO, clear them, with 14-byte threshold
            outb(self.port + MODEM_CONTROL, 0x0b); // IRQs enabled, RTS/DSR set
            outb(self.port + MODEM_CONTROL, 0x1e); // Set in loopback mode, test the serial chip
            outb(self.port + DATA, 0xae); // Test serial chip (send byte 0xAE and check if serial returns same byte)

            if inb(self.port + DATA) != 0xae {
                return Err(());
            }

            outb(self.port + MODEM_CONTROL, 0x0f);
        }

        Ok(())
    }

    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }

    fn is_transmit_empty(&mut self) -> bool {
        unsafe { (inb(self.port + LINE_STATUS) & 0x20) != 0 }
    }

    pub fn write_byte(&mut self, byte: u8) {
        while !self.is_transmit_empty() {}

        unsafe {
            outb(self.port + DATA, byte);
        }
    }

    fn serial_received(&self) -> bool {
        unsafe { (inb(self.port + LINE_STATUS) & 1) != 0 }
    }

    #[allow(dead_code)] // for reading input over serial later
    pub fn read_byte(&mut self) -> u8 {
        while !self.serial_received() {}

        unsafe {
            return inb(self.port + DATA);
        }
    }
}

impl fmt::Write for SerialPort {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

lazy_static! {
    pub static ref SERIAL1: Mutex<SerialPort> = {
        let mut port = unsafe { SerialPort::new(0x3f8) };
        port.init().expect("failed to initialise serial port");
        Mutex::new(port)
    };
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    interrupts::without_interrupts(|| {
        SERIAL1.lock().write_fmt(args).unwrap();
    });
}

#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => ($crate::serial::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! serial_println {
    () => ($crate::serial_print!("\n"));
    ($($arg:tt)*) => ($crate::serial_print!("{}\n", format_args!($($arg)*)));
}
