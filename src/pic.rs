use spin::Mutex;

use crate::port::outb;

pub const PIC1_OFFSET: u8 = 32;
pub const PIC2_OFFSET: u8 = PIC1_OFFSET + 8;

const PIC1: u16 = 0x20;
const PIC2: u16 = 0xa0;
const PIC1_COMMAND: u16 = PIC1;
const PIC1_DATA: u16 = PIC1 + 1;
const PIC2_COMMAND: u16 = PIC2;
const PIC2_DATA: u16 = PIC2 + 1;

pub struct Pic {
    offset: u8,
    command: u16,
    data: u16,
}

impl Pic {
    fn handles_interrupt(&self, id: u8) -> bool {
        self.offset <= id && id < self.offset + 8
    }

    unsafe fn end_of_interrupt(&mut self) {
        const PIC_EOI: u8 = 0x20;

        unsafe {
            outb(self.command, PIC_EOI);
        }
    }
}

pub struct ChainedPics {
    pics: [Pic; 2],
}

impl ChainedPics {
    pub const unsafe fn new(offset1: u8, offset2: u8) -> Self {
        ChainedPics {
            pics: [
                Pic {
                    offset: offset1,
                    command: PIC1_COMMAND,
                    data: PIC1_DATA,
                },
                Pic {
                    offset: offset2,
                    command: PIC2_COMMAND,
                    data: PIC2_DATA,
                },
            ],
        }
    }

    pub unsafe fn init(&mut self) {
        const ICW1_ICW4: u8 = 0x01; // Indicates that ICW4 will be present
        const ICW1_INIT: u8 = 0x10; // Initialization - required!

        const ICW4_8086: u8 = 0x01; // 8086/88 (MCS-80/85) mode

        const CASCADE_IRQ: u8 = 2;

        unsafe {
            // starts the initialization sequence (in cascade mode)
            outb(self.pics[0].command, ICW1_INIT | ICW1_ICW4);
            Self::io_wait();
            outb(self.pics[1].command, ICW1_INIT | ICW1_ICW4);
            Self::io_wait();

            // ICW2: Master PIC vector offset
            outb(self.pics[0].data, self.pics[0].offset);
            Self::io_wait();

            // ICW2: Slave PIC vector offset
            outb(self.pics[1].data, self.pics[1].offset);
            Self::io_wait();

            // ICW3: tell Master PIC that there is a slave PIC at IRQ2
            outb(self.pics[0].data, 1 << CASCADE_IRQ);
            Self::io_wait();

            // ICW3: tell Slave PIC its cascade identity
            outb(self.pics[1].data, CASCADE_IRQ);
            Self::io_wait();

            // ICW4: have the PICs use 8086 mode (and not 8080 mode)
            outb(self.pics[0].data, ICW4_8086);
            Self::io_wait();
            outb(self.pics[1].data, ICW4_8086);
            Self::io_wait();

            // Unmask both PICs
            outb(self.pics[0].data, 0);
            outb(self.pics[1].data, 0);
        }
    }

    pub fn handles_interrupt(&self, interrupt_id: u8) -> bool {
        self.pics.iter().any(|p| p.handles_interrupt(interrupt_id))
    }

    pub unsafe fn notify_end_of_interrupt(&mut self, interrupt_id: u8) {
        unsafe {
            if self.handles_interrupt(interrupt_id) {
                if self.pics[1].handles_interrupt(interrupt_id) {
                    self.pics[1].end_of_interrupt();
                }
                self.pics[0].end_of_interrupt();
            }
        }
    }

    fn io_wait() {
        const WAIT_PORT: u16 = 0x80;

        unsafe {
            outb(WAIT_PORT, 0);
        }
    }
}

pub static PICS: Mutex<ChainedPics> = Mutex::new(unsafe {
    ChainedPics::new(PIC1_OFFSET, PIC2_OFFSET)
});
