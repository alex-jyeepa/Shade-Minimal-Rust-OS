use lazy_static::lazy_static;
use x86_64::instructions::segmentation::{Segment, CS,DS};
use x86_64::instructions::tables::load_tss;
use x86_64::structures::gdt::{
    Descriptor, DescriptorFlags, GlobalDescriptorTable, SegmentSelector,
};
use x86_64::structures::tss::TaskStateSegment;
use x86_64::VirtAddr;
use spin::Mutex;

pub const DOUBLE_FAULT_IST_INDEX: u16 = 0;
const STACK_SIZE: usize = 4096 * 5;
pub const TINT: u16 = 1;
pub static mut STACK: [u8; STACK_SIZE] = [0; STACK_SIZE];
pub static mut TSS_STACK: [u8; STACK_SIZE] = [0; STACK_SIZE];

lazy_static! {
    static ref TSS: Mutex<TaskStateSegment> = {
        let mut tss = TaskStateSegment::new();
        tss.interrupt_stack_table[DOUBLE_FAULT_IST_INDEX as usize] = {
            let stack_start = VirtAddr::from_ptr(&raw const STACK);
            let stack_end = stack_start + STACK_SIZE as u64;
            stack_end
        };
        tss.privilege_stack_table[0] = {
            let stack_start = VirtAddr::from_ptr(&raw const TSS_STACK);
            let stack_end = stack_start + STACK_SIZE as u64;
            stack_end
        };
         tss.interrupt_stack_table[TINT as usize] = tss.interrupt_stack_table[DOUBLE_FAULT_IST_INDEX as usize]; // New

        Mutex::new(tss)
    };
}

unsafe fn tss_reference() -> &'static TaskStateSegment {
    let tss_ptr = &*TSS.lock() as *const TaskStateSegment;
    unsafe{& *tss_ptr}
}

pub fn set_interrupt_stack_table(index: usize, stack_end: VirtAddr) {
    TSS.lock().interrupt_stack_table[index] = stack_end;
}
struct Selectors {
    code_selector: SegmentSelector,
    data_selector:SegmentSelector,
    tss_selector: SegmentSelector,
    user_data_selector: SegmentSelector,
    user_code_selector:SegmentSelector,

}
lazy_static! {
    static ref GDT: (GlobalDescriptorTable, Selectors) = {
        let mut gdt = GlobalDescriptorTable::new();
        let kernel_data_flags =
            DescriptorFlags::USER_SEGMENT | DescriptorFlags::PRESENT | DescriptorFlags::WRITABLE;
        let code_selector = gdt.add_entry(Descriptor::kernel_code_segment());
        let data_selector = gdt.add_entry(Descriptor::UserSegment(kernel_data_flags.bits()));
        let tss = unsafe {tss_reference()};
        let tss_selector = gdt.add_entry(Descriptor::tss_segment(tss));
        let user_data_selector = gdt.add_entry(Descriptor::user_data_segment());
        let user_code_selector = gdt.add_entry(Descriptor::user_code_segment());
        (
            gdt,
            Selectors{
            code_selector, data_selector, tss_selector, user_data_selector, user_code_selector,
            }
        )
    };
}

pub unsafe fn init() {
    GDT.0.load();
    unsafe {
        CS::set_reg(GDT.1.code_selector);
        DS::set_reg(GDT.1.data_selector);
        load_tss(GDT.1.tss_selector);
    }
}

#[inline(always)]
pub unsafe fn set_usermode_segs() -> (u16, u16) {
    use x86_64::PrivilegeLevel;

    let (mut cs, mut ds) = (GDT.1.user_code_selector, GDT.1.user_data_selector);
    cs.0 |= PrivilegeLevel::Ring3 as u16;
    ds.0 |= PrivilegeLevel::Ring3 as u16;
    unsafe { DS::set_reg(ds) };
    (cs.0, ds.0)
}


