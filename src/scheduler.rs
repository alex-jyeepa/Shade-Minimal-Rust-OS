extern crate alloc;

use alloc::collections::vec_deque::VecDeque as Deque;
use alloc::vec::Vec;
use alloc::boxed::Box;
use spin::RwLock;
use lazy_static::lazy_static;
use x86_64::instructions::interrupts;
use x86_64::VirtAddr;
use crate::gdt;
use core::arch::asm;

const SYSTEM_STACK_BYTES: usize = 8192;
const TRAP_FRAME_BYTES: usize = 160;
const APPLICATION_STACK_BYTES: usize = 8192;

#[derive(Debug)]
#[repr(C)]
pub struct Context {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rbp: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rbx: u64,
    pub rax: u64,
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

lazy_static! {
    static ref TASK_POOL: RwLock<Deque<Box<Task>>> = RwLock::new(Deque::new());
    static ref ACTIVE_TASK: RwLock<Option<Box<Task>>> = RwLock::new(None);
}

struct Task {
    saved_state: u64,
    system_memory: Vec<u8>,
    system_memory_top: u64,
    application_memory: Vec<u8>,
}

pub fn spawn_task(entry_point: fn() -> ()) {
    let mut fresh_task = Box::new(Task {
        system_memory: Vec::with_capacity(SYSTEM_STACK_BYTES),
        system_memory_top: 0,
        saved_state: 0,
        application_memory: Vec::with_capacity(APPLICATION_STACK_BYTES),
    });
    
    fresh_task.system_memory_top = {
        let base_addr = VirtAddr::from_ptr(fresh_task.system_memory.as_ptr());
        let top_addr = base_addr + SYSTEM_STACK_BYTES;
        top_addr.as_u64()
    };
    
    fresh_task.saved_state = fresh_task.system_memory_top - (TRAP_FRAME_BYTES as u64);
    
    let exec_ctx = unsafe {
        let ptr = fresh_task.saved_state as *mut Context;
        &mut *ptr
    };
    
    exec_ctx.rip = entry_point as u64;
    exec_ctx.cs = 0x8; 
    exec_ctx.rsp = {
        let app_base = VirtAddr::from_ptr(fresh_task.application_memory.as_ptr());
        let app_top = app_base + APPLICATION_STACK_BYTES;
        app_top.as_u64()
    };
        
    unsafe {
        asm! {
            "pushf",
            "pop {temp}",
            temp = lateout(reg) exec_ctx.rflags,
        }
    }    

    interrupts::disable();
    {
        let mut pool = TASK_POOL.write();
        pool.push_back(fresh_task);
    }
    interrupts::enable();
    
}

pub fn switch_task(current_ctx: &Context) -> usize {
    let mut pool_handle = TASK_POOL.write();
    let mut active_handle = ACTIVE_TASK.write();
    
    if let Some(existing) = active_handle.take() {
        let mut mutable_task = existing;
        let target_addr = mutable_task.saved_state as *mut Context;
        
        unsafe {
            let src = current_ctx as *const Context;
            core::ptr::copy_nonoverlapping(src, target_addr, 1);
        }
        
        pool_handle.push_back(mutable_task);
    }
    
    let next_task = pool_handle.pop_front();
    *active_handle = next_task;
    
    match active_handle.as_ref() {
        Some(t) => {
            gdt::set_interrupt_stack_table(
                0x1,
                VirtAddr::new(t.system_memory_top)
            );
            t.saved_state as usize
        }
        None => 0x0,
    }
}