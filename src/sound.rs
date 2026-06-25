
use x86_64::instructions::port::Port;
use core::arch::asm;

const PIT_CHANNEL_0: u16 = 0x40;
const PIT_CHANNEL_2: u16 = 0x42;
const PIT_COMMAND: u16 = 0x43;
const PC_SPEAKER_PORT: u16 = 0x61;

fn outb(port: u16, value: u8) {
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") value);
    }
}

fn inb(port: u16) -> u8 {
    let value: u8;
    unsafe {
        asm!("in al, dx", out("al") value, in("dx") port);
    }
    value
}

fn read_pit_count() -> u16 {
    outb(PIT_COMMAND, 0x00);
    let low = inb(PIT_CHANNEL_0) as u16;
    let high = inb(PIT_CHANNEL_0) as u16;
    (high << 8) | low
}

pub fn delay_ms(ms: u32) {
    let ticks_per_ms = 1193;
    let target_ticks = ms * ticks_per_ms;
    
    let start = read_pit_count();
    loop {
        let current = read_pit_count();
        let elapsed = if current <= start {
            start - current
        } else {
            (0xFFFF - current) + start
        };
        
        if elapsed >= target_ticks as u16 {
            break;
        }
    }
}

pub fn play_tone(frequency: u32, duration_ms: u32) {
    if frequency == 0 { return; }
    
    let divisor = 1193180 / frequency;
    
    let mut pit_command = Port::new(PIT_COMMAND);
    let mut pit_channel_2 = Port::new(PIT_CHANNEL_2);
    let mut speaker_port = Port::new(PC_SPEAKER_PORT);
    
    unsafe {
        pit_command.write(0xB6u8);
        pit_channel_2.write((divisor & 0xFF) as u8);
        pit_channel_2.write((divisor >> 8) as u8);
        
        let speaker_control: u8 = speaker_port.read();
        speaker_port.write(speaker_control | 0x03);
        
        delay_ms(duration_ms);
        
        speaker_port.write(speaker_control & 0xFC);
    }
}

// Test function to play a sequence of tones
pub fn play_startup_sound() {
    let notes = [
        (262, 250),
        (330, 250),
        (392, 250),
        (523, 500),
    ];
    
    for (freq, duration) in notes.iter() {
        play_tone(*freq, *duration);
        delay_ms(50);
    }
}