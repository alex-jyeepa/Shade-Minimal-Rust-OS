#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(siso_os::test_runner)]
#![reexport_test_harness_main = "test_main"]
#![feature(naked_functions)]
extern crate alloc;

use alloc::string::String;
use siso_os::shell::echo::echo;
use siso_os::shell::useradd::useradd;
use siso_os::shell::mkdir::mkdir;
use siso_os::shell::su::su;
use alloc::sync::Arc;
use bootloader::{entry_point, BootInfo};
use core::panic::PanicInfo;
use spin::Mutex;
use siso_os::filesystem::FileSystem;
use siso_os::filesystem::authentication::Authentication;
use siso_os::{println, scheduler, serial_println};
use siso_os::fat16::FAT16;
use siso_os::shell::cd::cd;
use siso_os::shell::chown::chown;
use siso_os::shell::chmod::chmod;
use siso_os::shell::ls::ls;
use siso_os::shell::clear::clear;
use siso_os::shell::exit::exit;
use siso_os::shell::rm::rm;
use siso_os::shell::groupadd::groupadd;
use siso_os::shell::groupdel::groupdel;
use siso_os::shell::usermod::usermod;
use siso_os::shell::Shell;
use siso_os::shell::touch::touch;
use siso_os::task::{Task, executor::Executor};
use siso_os::task::keyboard;
use siso_os::syscalls::{self, USERSPACE_ADDRESS, STACK_ADDRESS, STACK_SIZE};
use siso_os::sound::{play_startup_sound, delay_ms};
entry_point!(kernel_main);

fn thread1() {
    scheduler::spawn_task(thread2);
    scheduler::spawn_task(thread3);
    
    loop {
            serial_println!("Thread 1");
             x86_64::instructions::hlt();
    }
}

fn thread2() {
    loop {
        serial_println!("Thread 2");
         x86_64::instructions::hlt();

    }
}

fn thread3(){
    loop {
        serial_println!("Thread 3");
         x86_64::instructions::hlt();
    }
}

async fn list_drive() {
    let f = FAT16::new().await;

    // match f.create_dir_entry_in_root("new_dir", true).await {
    //     Ok(_) => println!("Directory created successfully"),
    //     Err(e) => println!("Failed to create directory: {}", e),
    // }
    // match f.create_dir_entry_in_root("new_file", false).await {
    //     Ok(_) => println!("File created successfully"),
    //     Err(e) => println!("Failed to create file: {}", e),
    // }

    for entry in f.list_sub_directories(&f.root().await).await.unwrap() {
        println!("{}", entry);
    }
}

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    use siso_os::memory;
    use siso_os::allocator;
    use siso_os::memory::BootInfoFrameAllocator;
    use x86_64::VirtAddr;

    siso_os::init();
    delay_ms(1000);
    play_startup_sound();

    println!();
    println!();
    println!();
    println!("
                                     _/-\\_
                                  .-`-:-:-`-.
                                 /-:-:-:-:-:-\\
                                 \\:-:-:-:-:-:/
                                  |`       `|
                                  |         |
                                  `\\       /'
                                    `-._.-'
                                       `");

    println!("
                   _____ _____  _____  ____     ____   _____ 
                 / ____ |_   _|/ ____|/ __ \\   / __ \\ / ____|
                 | (___   | | | (___ | |  | | | |  | | (___  
                  \\___ \\  | |  \\___ \\| |  | | | |  | |\\___ \\ 
                 ____) | _| |_ ____) | |__| | | |__| |____) |
                 |_____/|_____|_____/ \\____/   \\____/|_____/ ");
    println!();
    println!();
    println!();
    println!();

    let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(phys_mem_offset) };
    let mut frame_allocator = unsafe {
        BootInfoFrameAllocator::init(&boot_info.memory_map)
    };
    
    allocator::init_heap(&mut mapper, &mut frame_allocator).expect("heap initialization failed");
    // scheduler::spawn_task(thread1);
    Authentication::init();
    FileSystem::init();
    // unsafe {
    //     syscalls::syscall_init();
    // }
    
    //  if let Err(e) = syscalls::init_userspace(&mut mapper, &mut frame_allocator) {
    //     println!("Failed to initialize userspace: {:?}", e);
    // } else {
    //     unsafe {
    //         syscalls::usermode(USERSPACE_ADDRESS, STACK_ADDRESS + STACK_SIZE - 8);
    //     }
    // }

    let shell = Arc::new(Mutex::new(Shell::new()));
    shell.lock().register_command(String::from("echo"), echo);
    shell.lock().register_command(String::from("useradd"), useradd);
    shell.lock().register_command(String::from("su"), su);
    shell.lock().register_command(String::from("exit"), exit);
    shell.lock().register_command(String::from("mkdir"), mkdir);
    shell.lock().register_command(String::from("touch"), touch);
    shell.lock().register_command(String::from("rm"), rm);
    shell.lock().register_command(String::from("ls"), ls);
    shell.lock().register_command(String::from("cd"), cd);
    shell.lock().register_command(String::from("chown"), chown);
    shell.lock().register_command(String::from("chmod"), chmod);
    shell.lock().register_command(String::from("clear"), clear);
    shell.lock().register_command(String::from("groupadd"), groupadd);
    shell.lock().register_command(String::from("groupdel"), groupdel);
    shell.lock().register_command(String::from("usermod"), usermod);
    shell.lock().print_prompt();
    
    let mut executor = Executor::new();
    executor.spawn(Task::new(keyboard::handle_keypresses(shell.clone())));
    executor.spawn(Task::new(list_drive()));
    executor.run();
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    siso_os::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    siso_os::test_panic_handler(info)
}

#[test_case]
fn trivial_assertion() {
    assert_eq!(1, 1);
}