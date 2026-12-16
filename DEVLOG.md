Session 1:
- Went through the general roadmap of the project
- Set up WSL
- Went through the first post of the Writing an OS in Rust blog, and used it to create a freestanding Rust binary

Session 2:
- Learnt about the boot process, kernels and printing to VGA buffer
- Set up running the kernel
- Set up writing to the VGA buffer with a safe interface (only 1 unsafe block!!)

Session 3:
- Not following the blog, used Claude and OSDev Wiki to build serial port driver from scratch

Session 4:
- Created a custom testing framework to be able to write unit and integration tests
- Got to use the previously implemented serial port driver to provide console outputs for the tests and to interact with QEMU

Session 5:
- Wrote the Interrupt Descriptor Table (IDT) from scratch rather than using the x86_64 crate like the blog does
- Used the x86_64 crate source code, OSDev Wiki and Claude to understand how it worked
- Also made the DescriptorTablePointer generic so it can be reused when implementing the Global Descriptor Table
- Added compiler size checks on the structs so they match the layout the CPU expects to prevent crashing the kernel
- Learnt that the CPU keeps reading the IDT after it's initially loaded with `lidt` so I made `load` takes `&'static self` so the table lives forever