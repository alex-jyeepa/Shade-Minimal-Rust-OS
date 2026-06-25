use crate::{hlt_loop, port, serial_println};

use lazy_static::lazy_static;
use x86_64::instructions::tables::lidt;
use x86_64::registers::segmentation::{Segment, CS};
use x86_64::structures::DescriptorTablePointer;
use x86_64::structures::gdt::SegmentSelector;
use x86_64::structures::idt::InterruptStackFrame;
use x86_64::VirtAddr;
use core::arch::naked_asm;
use crate::scheduler;
use crate::scheduler::Context;
use crate::task::keyboard;

type IDTHandler = extern "x86-interrupt" fn();

#[derive(Copy, Clone)]
#[repr(C, packed)]
struct IDTEntry {
    handler_low: u16,
    gdt_selector: u16,
    options: u16,
    handler_mid: u16,
    handler_hi: u32,
    reserved: u32,
}

impl IDTEntry {
    fn new(
        handler: *const IDTHandler,
        gdt_selector: SegmentSelector,
        int_stack_idx: u8,
        disable_interrupts: bool,
        dpl_priv: u8,
    ) -> IDTEntry {
        let mut options: u16 = int_stack_idx as u16 & 0b111;
        if !disable_interrupts {
            options |= 1 << 8;
        }
        options |= 1 << 9;
        options |= 1 << 10;
        options |= 1 << 11;
        options |= (dpl_priv as u16 & 0b11) << 13;
        options |= 1 << 15;
        let handler_ptr = handler as u64;
        let handler_low = (handler_ptr & 0xFFFF) as u16;
        let handler_mid = ((handler_ptr >> 16) & 0xFFFF) as u16;
        let handler_hi = (handler_ptr >> 32) as u32;
        let gdt_selector = gdt_selector.0;
        IDTEntry {
            handler_low,
            handler_mid,
            handler_hi,
            options,
            gdt_selector,
            reserved: 0,
        }
    }

    fn empty() -> IDTEntry {
        IDTEntry {
            handler_low: 0,
            handler_mid: 0,
            handler_hi: 0,
            options: 0,
            gdt_selector: CS::get_reg().0,
            reserved: 0,
        }
    }
}

#[repr(C, packed)]
struct InterruptDescriptorTable([IDTEntry; 0x100]);
lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut vectors = [IDTEntry::empty(); 0x100];
        macro_rules! idt_entry {
            ($i:literal, $e:expr) => {
                vectors[$i] =
                    IDTEntry::new($e as *const IDTHandler, CS::get_reg(), 0, true, 0);
            };
        }
        idt_entry!(0, div_by_zero);
        idt_entry!(3, breakpoint);
        vectors[8] = IDTEntry::new(
            double_fault as *const IDTHandler,
            CS::get_reg(),
            (crate::gdt::DOUBLE_FAULT_IST_INDEX as u8)+ 1,
            true,
            0,
        );
        idt_entry!(13, gpf);
        idt_entry!(14, page_fault);
        vectors[32] = IDTEntry::new(
            timer as *const IDTHandler,
            CS::get_reg(),
            1,
            true,
            0,
        );
        idt_entry!(33, keyboard);
        idt_entry!(46, ide);
        InterruptDescriptorTable(vectors)
    };
}

impl InterruptDescriptorTable {
    fn load(&'static self) {
        let idt_ptr = DescriptorTablePointer {
            base:  VirtAddr::from_ptr(self as *const _),
            limit: (size_of::<Self>() - 1) as u16,
        };
        serial_println!(" - Setting up IDT with {} entries", IDT.0.len());
        serial_println!(" - IDT ptr address: {:x}", &idt_ptr as *const _ as u64);
        serial_println!(
            " - IDT address: {:x}",
            &IDT.0 as *const _ as u64
        );
        unsafe {
            lidt(&idt_ptr);
        }
        serial_println!(" - IDT loaded");
    }
}



#[naked]
pub extern "x86-interrupt" fn timer (_stack_frame: InterruptStackFrame) {
  unsafe {
    naked_asm!(
    "cli",

    "push rax",
    "push rbx",
    "push rcx",
    "push rdx",

    "push rdi",
    "push rsi",
    "push rbp",
    "push r8",

    "push r9",
    "push r10",
    "push r11",
    "push r12",

    "push r13",
    "push r14",
    "push r15",

    "mov rdi, rsp",
    "call {handler}",
    "cmp rax, 0",
    "je 2f",
    "mov rsp, rax",
    "2:",

    "pop r15",
    "pop r14",
    "pop r13",

    "pop r12",
    "pop r11",
    "pop r10",
    "pop r9",

    "pop r8",
    "pop rbp",
    "pop rsi",
    "pop rdi",

    "pop rdx",
    "pop rcx",
    "pop rbx",
    "pop rax",
    "sti",
    "iretq",
    handler = sym timer_handler);
  }
}
extern "C" fn timer_handler(context: &mut Context) -> usize {
    let next_stack = scheduler::switch_task(context);

    port::end_of_interrupt(32);
    next_stack
}

extern "x86-interrupt" fn keyboard(
    _stack_frame: InterruptStackFrame
) {
    use x86_64::instructions::port::Port;

    let mut port = Port::new(0x60);
    let scancode: u8 = unsafe { port.read() };
    keyboard::add_scancode(scancode);
    port::end_of_interrupt(33);
}
extern "x86-interrupt" fn div_by_zero(stack_frame: &mut InterruptStackFrame) {
    serial_println!(" !! div by zero {:?}", stack_frame);
}

extern "x86-interrupt" fn breakpoint(stack_frame: &mut InterruptStackFrame) {
    serial_println!(" !! int3 {:?}", stack_frame);
}

extern "x86-interrupt" fn page_fault(stack_frame: &mut InterruptStackFrame, err_code: u64) {
    use x86_64::registers::control::Cr2;

    serial_println!("EXCEPTION: PAGE FAULT");
    serial_println!("Accessed Address: {:?}", Cr2::read());
    serial_println!("Error Code: {:?}", err_code);
    serial_println!("{:#?}", stack_frame);
    hlt_loop();
}

extern "x86-interrupt" fn gpf(stack_frame: &mut InterruptStackFrame, err_code: u64) {
    serial_println!(" !! gpf! err code: {} {:?}", err_code, stack_frame);
    loop {}
}

extern "x86-interrupt" fn double_fault(stack_frame: &mut InterruptStackFrame, err_code: u64) {
    serial_println!(" !! double fault! err code: {} {:?}", err_code, stack_frame);
    loop {}
}

extern "x86-interrupt" fn ide(_stack_frame: &mut InterruptStackFrame) {
    serial_println!(" # IDE IRQ");
}

pub fn init() {
    IDT.load();
}