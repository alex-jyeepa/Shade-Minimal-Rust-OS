use crate::gdt;
use x86_64::{
    structures::paging::{
        mapper::MapToError, FrameAllocator, Mapper, Page, PageTableFlags, Size4KiB,
    },
    VirtAddr,
};
use core::arch::asm;
use core::arch::naked_asm;
use crate::println;

pub const USERSPACE_ADDRESS: u64 = 0x800000;
pub const STACK_ADDRESS: u64 = 0x900000;
pub const STACK_SIZE: u64 = 0x10000;

pub unsafe extern "C" fn test_userspace() {
    unsafe {
        asm!(
            "mov rax, 60",
            "mov rdi, 12",
            "mov rsi, 30",
            "mov rdx, 5",
            "mov r10, 100",
            "syscall",
            "mov rax, 1",
            "mov rdi, 0",
            "syscall",
            "2:",
            "jmp 2b",
            options(noreturn)
        );
    }
}

pub fn map_userspace_program(
    mapper: &mut impl Mapper<Size4KiB>,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
) -> Result<(), MapToError<Size4KiB>> {
    
    let pages_to_map = 1;
    let prog_size = pages_to_map * 4096;
    
    println!("Mapping {} bytes ({} pages) for userspace program", prog_size, pages_to_map);
    
    let start_addr = VirtAddr::new(USERSPACE_ADDRESS);
    let end_addr = start_addr + (pages_to_map * 4096) - 1u64;
    let start_page = Page::containing_address(start_addr);
    let end_page = Page::containing_address(end_addr);
    let page_range = Page::range_inclusive(start_page, end_page);
    
    let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE | PageTableFlags::USER_ACCESSIBLE;

    for page in page_range {
        let frame = frame_allocator
            .allocate_frame()
            .ok_or(MapToError::FrameAllocationFailed)?;
        
        unsafe {
            mapper.map_to(page, frame, flags, frame_allocator)?.flush();
        }
    }

    let stack_start = VirtAddr::new(STACK_ADDRESS);
    let stack_end = stack_start + STACK_SIZE - 1u64;
    let stack_start_page = Page::containing_address(stack_start);
    let stack_end_page = Page::containing_address(stack_end);
    let stack_page_range = Page::range_inclusive(stack_start_page, stack_end_page);

    for page in stack_page_range {
        let frame = frame_allocator
            .allocate_frame()
            .ok_or(MapToError::FrameAllocationFailed)?;
        
        unsafe {
            mapper.map_to(page, frame, flags, frame_allocator)?.flush();
        }
    }
    
    unsafe {
        let dest_ptr = USERSPACE_ADDRESS as *mut u8;
        let src_ptr = test_userspace as *const u8;
        
        let copy_size = prog_size.max(4096);
        core::ptr::copy_nonoverlapping(src_ptr, dest_ptr, copy_size);
    }
    
    Ok(())
}

pub unsafe fn execute_userspace_program() {
    const USERSPACE_VIRT_ADDR: u64 = 0x800000;
    let user_fn: unsafe extern "C" fn() = unsafe { core::mem::transmute(USERSPACE_VIRT_ADDR as *const ()) };
    unsafe { user_fn() };
}

pub fn init_userspace(mapper: &mut impl Mapper<Size4KiB>, frame_allocator: &mut impl FrameAllocator<Size4KiB>) -> Result<(), MapToError<Size4KiB>> {
    map_userspace_program(mapper, frame_allocator)?;
    Ok(())
}


const MSR_FMASK: u64 = 0xc0000084;
const MSR_LSTAR: u64 = 0xc0000082;
const MSR_STAR:  u64 = 0xc0000081;
const MSR_EFER:  u64 = 0xc0000080;
const EFER_SCE:  u64 = 1 << 0;

pub unsafe fn syscall_init() {
    let handler_addr = syscall_handler as *const () as u64;
  

    let mut efer_low: u32;
    let mut efer_high: u32;
    unsafe {
        asm!(
            "rdmsr",
            in("rcx") MSR_EFER,
            out("eax") efer_low,
            out("edx") efer_high,
            options(nostack, preserves_flags),
        );

        efer_low |= EFER_SCE as u32;
        asm!(
            "wrmsr",
            in("rcx") MSR_EFER,
            in("eax") efer_low,
            in("edx") efer_high,
            options(nostack, preserves_flags),
        );

        asm!(
            "xor rdx, rdx",
            "mov rax, 0x200",
            "wrmsr",
            in("rcx") MSR_FMASK,
            out("rdx") _,
            out("rax") _,
            options(nostack, preserves_flags),
        );

        asm!(
            "mov rdx, rax",
            "shr rdx, 32",
            "wrmsr",
            in("rax") handler_addr,
            in("rcx") MSR_LSTAR,
            out("rdx") _,
            options(nostack, preserves_flags),
        );

        asm!(
            "xor rax, rax",
            "mov rdx, 0x230008",
            "wrmsr",
            in("rcx") MSR_STAR,
            out("rax") _,
            out("rdx") _,
            options(nostack, preserves_flags),
        );
    }
}

#[naked]
extern "C" fn syscall_handler() {
    unsafe {
        naked_asm!(
            "push rcx",
            "push r11",
            "push rbp",
            "push rbx",
            "push r12",
            "push r13",
            "push r14",
            "push r15",
            "mov rbp, rsp",
            "mov rcx, r10",
            "mov r8, rax",
            "call {syscall_handler_inner}",
            "mov rsp, rbp",
            "pop r15", 
            "pop r14",
            "pop r13",
            "pop r12",
            "pop rbx",
            "pop rbp",
            "pop r11",
            "pop rcx",
            "sysretq",
            syscall_handler_inner = sym syscall_handler_inner
        );
    }
}

    #[inline(never)]
    extern "sysv64" fn syscall_handler_inner(arg0: u64, arg1: u64, arg2: u64, arg3: u64, syscall: u64) -> u64 {
        let retval: u64 = match syscall {
            60 => {
                println!("Exit called with code {}", arg0);
                0
            }
            1 => {

                println!("Userspace println: {} {} {} {}", arg0, arg1, arg2, arg3);
                0
            }
            _ => {
                println!("Syscall number: {} with parameters {} {} {} {}", syscall, arg0, arg1, arg2, arg3);
                0
            }
        };
        retval
    }

pub unsafe fn usermode(code: u64, stack_end: u64) {
    let (cs_idx, ds_idx) = unsafe { gdt::set_usermode_segs() };
    x86_64::instructions::tlb::flush_all();
    unsafe {
        asm!(
            "push {ds}",
            "push {rsp_val}",
            "push 0x200",
            "push {cs}",
            "push {rip}",
            "iretq",
            ds = in(reg) ds_idx as u64,
            rsp_val = in(reg) stack_end,
            cs = in(reg) cs_idx as u64,
            rip = in(reg) code,
            options(noreturn),
        );
    }
}