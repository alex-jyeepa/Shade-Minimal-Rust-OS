use alloc::format;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use core::fmt::{self, Display, Debug};
use core::convert::TryInto;
use alloc::vec::Vec;
use core::cmp::PartialEq;
use crate::port::Port;
use crate::{serial_print, serial_println};

pub(crate) const SECTOR_SIZE: usize = 512;
pub const DIR_ENTRY_SIZE: usize = 32;
#[derive(Copy, Clone)]
pub struct SizedString<const N: usize>([u8; N]);

pub(crate) static IDE: IDE = IDE::new_primary_master();

impl<const N: usize> SizedString<N> {
    pub fn new(c: &[u8]) -> Self {
        Self(c.try_into().unwrap())
    }
}

impl<const N: usize> Display for SizedString<N> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for c in self.0.iter() {
            write!(f, "{}", *c as char)?;
        }
        Ok(())
    }
}

impl<const N: usize> Debug for SizedString<N> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        Display::fmt(self, f)
    }
}

pub struct IDE {
    io_port: Port<u16>,
    sel_port: Port<u8>,
    err_io_port: Port<u8>,
    sec_count_port: Port<u8>,
    lba0: Port<u8>,
    lba1: Port<u8>,
    lba2: Port<u8>,
    ctl_port: Port<u8>,
}

impl IDE {
    pub const fn new_primary_master() -> IDE {
        IDE {
            io_port: Port::<u16>::new(0x1F0),
            sel_port: Port::<u8>::new(0x1F6),
            err_io_port: Port::<u8>::new(0x1F1),
            sec_count_port: Port::<u8>::new(0x1F2),
            lba0: Port::<u8>::new(0x1F3),
            lba1: Port::<u8>::new(0x1F4),
            lba2: Port::<u8>::new(0x1F5),
            ctl_port: Port::<u8>::new(0x1F7),
        }
    }

    pub const fn new_secondary_master() -> IDE {
        IDE {
            io_port: Port::<u16>::new(0x170),
            sel_port: Port::<u8>::new(0x176),
            err_io_port: Port::<u8>::new(0x171),
            sec_count_port: Port::<u8>::new(0x172),
            lba0: Port::<u8>::new(0x173),
            lba1: Port::<u8>::new(0x174),
            lba2: Port::<u8>::new(0x175),
            ctl_port: Port::<u8>::new(0x177),
        }
    }

    async fn wait_ready(&self) {
        while !self.is_ready() {}
    }

    fn is_ready(&self) -> bool {
        let status = self.ctl_port.read();
        if status & 0xA1 != 0 { // BSY or ERR or DF set
            false
        } else {
            status & 8 != 0 // DRQ set
        }
    }

    pub(crate) async fn read_sectors(&self, lba: usize, cnt: usize, buf: &mut [u8]) {
        self.sel_port.write(0xE0 | ((lba >> 24) as u8 & 0xF) | (1 << 4));
        self.err_io_port.write(0); // wait
        self.sec_count_port.write(cnt as u8); // read cnt sectors
        self.lba0.write(lba as u8); // write logical block address
        self.lba1.write((lba >> 8) as u8);
        self.lba2.write((lba >> 16) as u8);
        self.ctl_port.write(0x20); // read cmd


        for i in 0..cnt {
            self.wait_ready().await;

            for j in 0..SECTOR_SIZE / 2 {
                let b = self.io_port.read(); // read 2 bytes of data
                buf[i * SECTOR_SIZE + j * 2] = b as u8;
                buf[i * SECTOR_SIZE + j * 2 + 1] = (b >> 8) as u8;
            }

            for _ in 0..4 {
                self.ctl_port.read(); // wait a bit for status to be set
            }
        }
    }

    pub async fn write_sectors(&self, lba: usize, cnt: usize, buf: &[u8]) {
        self.sel_port.write(0xE0 | ((lba >> 24) as u8 & 0xF) | (1 << 4));
        self.err_io_port.write(0); // wait
        self.sec_count_port.write(cnt as u8); // write cnt sectors
        self.lba0.write(lba as u8); // write logical block address
        self.lba1.write((lba >> 8) as u8);
        self.lba2.write((lba >> 16) as u8);
        self.ctl_port.write(0x30); // write cmd

        for i in 0..cnt {
            self.wait_ready().await;

            for j in 0..SECTOR_SIZE / 2 {
                let b = (buf[i * SECTOR_SIZE + j * 2] as u16) | ((buf[i * SECTOR_SIZE + j * 2 + 1] as u16) << 8);
                self.io_port.write(b);
            }

            for _ in 0..4 {
                self.ctl_port.read();
            }
        }
    }

    pub async fn read(&self, address: usize, buf: &mut [u8]) {
        let mut v: Vec<u8> = Vec::new();
        v.resize(buf.len() + SECTOR_SIZE * 2, 0);

        let first_sector = address / SECTOR_SIZE;
        let read_sectors = v.len() / SECTOR_SIZE;
        let start_address = address % SECTOR_SIZE;

        self.read_sectors(first_sector, read_sectors, &mut v).await;


        buf.copy_from_slice(&v[start_address..(start_address+buf.len())]);
    }

    pub async fn write(&self, address: usize, buf: &[u8]) {
        let mut v: Vec<u8> = Vec::new();
        v.resize(buf.len() + SECTOR_SIZE * 2, 0);

        let first_sector = address / SECTOR_SIZE;
        let write_sectors = v.len() / SECTOR_SIZE;
        let start_address = address % SECTOR_SIZE;

        v[start_address..(start_address+buf.len())].copy_from_slice(buf);

        self.write_sectors(first_sector, write_sectors, &v).await;
    }
}

#[derive(Debug)]
#[repr(C)]
#[repr(packed)]
#[derive(Copy, Clone)]
pub struct BPB {
    pub BS_jmp_boot: [u8; 3],
    pub BS_OEM_name: SizedString<8>,
    pub BPB_bytes_per_sec: u16,
    pub BPB_sec_per_clus: u8,
    pub BPB_reserved_sec_cnt: u16,
    pub BPB_num_fats: u8,
    pub BPB_root_ent_cnt: u16,
    pub BPB_total_sec_16: u16,
    pub BPB_media: u8,
    pub BPB_fat_sz_16: u16,
    pub BPB_sec_per_trk: u16,
    pub BPB_num_heads: u16,
    pub BPB_hidd_sec: u32,
    pub BPB_total_sec_32: u32,
    pub BS_drive_num: u8,
    pub BS_reserved1: u8,
    pub BS_boot_sig: u8,
    pub BS_vol_id: u32,
    pub BS_vol_lab: SizedString<11>,
    pub BS_file_sys_type: SizedString<8>,
}

#[derive(Debug)]
#[derive()]
#[repr(C)]
#[repr(packed)]
#[derive(Copy, Clone)]
pub struct DirEntry {
    pub DIR_Name: SizedString<11>,
    pub DIR_Attr: u8,
    pub DIR_NTRes: u8,
    pub DIR_CrtTimeTenth: u8,
    pub DIR_CrtTime: u16,
    pub DIR_CrtDate: u16,
    pub DIR_LstAccDate: u16,
    pub DIR_FstClusHI: u16,
    pub DIR_WrtTime: u16,
    pub DIR_WrtDate: u16,
    pub DIR_FstClusLO: u16,
    pub DIR_FileSize: u32,
}

#[allow(dead_code)]
pub struct FAT16 {
    pub bpb: Arc<BPB>,
    pub first_root_sector: usize,
    pub root_directory_sectors: usize,
    pub first_data_sector: usize,
    pub cluster_count: usize,
}

impl<const N: usize> PartialEq<SizedString<N>> for [u8; 11] {
    fn eq(&self, other: &SizedString<N>) -> bool {
        self.iter().zip(other.0.iter()).all(|(a, b)| a == b)
    }
}

impl FAT16 {
    pub async fn new() -> FAT16 {
        let mut buf = [0u8; 512];
        IDE.read(0, &mut buf).await;

        let bpb: BPB = unsafe { *(buf.as_ptr() as *const BPB) };
        let first_root_sector = bpb.BPB_reserved_sec_cnt as usize + bpb.BPB_num_fats as usize * bpb.BPB_fat_sz_16 as usize;
        let root_directory_sectors = (bpb.BPB_root_ent_cnt as usize * 32) / 512;
        let first_data_sector = first_root_sector + root_directory_sectors;
        let cluster_count = (bpb.BPB_total_sec_32 as usize - first_data_sector) / bpb.BPB_sec_per_clus as usize;

        FAT16 {
            bpb: Arc::new(bpb),
            first_root_sector,
            root_directory_sectors,
            first_data_sector,
            cluster_count,
        }
    }

    pub async fn root(& self) -> DirEntry {
        DirEntry {
            DIR_Name: SizedString::new(b"ROOT       "),
            DIR_Attr: 0x10, // Directory attribute
            DIR_NTRes: self.bpb.BPB_root_ent_cnt as u8,
            DIR_CrtTimeTenth: 0,
            DIR_CrtTime: 0,
            DIR_CrtDate: 0,
            DIR_LstAccDate: 0,
            DIR_FstClusHI: 0,
            DIR_WrtTime: 0,
            DIR_WrtDate: 0,
            DIR_FstClusLO: 2, // First cluster for root directory
            DIR_FileSize: 0,
        }
    }

    pub fn root_addr(&self) -> usize {
        self.first_root_sector * self.bpb.BPB_bytes_per_sec as usize
    }

    async fn next_cluster(&self, cluster: u16) -> Option<u16> {
        let fat_index = cluster as usize * 2; // each entry is 2 bytes
        let mut buf = [0u8; 2];
        IDE.read(self.bpb.BPB_reserved_sec_cnt as usize * SECTOR_SIZE + fat_index, &mut buf).await;

        let next_cluster = u16::from_le_bytes(buf);
        if next_cluster == 0xFFF8 || next_cluster == 0x0000 {
            None
        } else {
            Some(next_cluster)
        }
    }

    fn cluster_bytes(&self) -> usize {
        self.bpb.BPB_bytes_per_sec as usize * self.bpb.BPB_sec_per_clus as usize
    }

    pub async fn read_data(&self, d: &DirEntry) -> Option<Vec<u8>> {
        if d.is_dir() {
            return None;
        }
        let mut buf = Vec::new();
        let mut to_read = d.DIR_FileSize as usize;
        buf.resize(to_read, 0);
        let mut idx = 0usize;
        let cluster_bytes = self.cluster_bytes();

        let mut cluster = Some(d.DIR_FstClusLO);
        while let Some(cl) = cluster {
            IDE.read(self.cluster_addr(cl), &mut buf[idx..idx + cluster_bytes.min(to_read)]).await;

            if to_read <= cluster_bytes {
                break;
            }
            to_read -= cluster_bytes;
            idx += cluster_bytes;

            cluster = self.next_cluster(cl).await;
        }
        Some(buf)
    }

    pub async fn list_sub_directories(&self, dir: &DirEntry) -> Option<Vec<DirEntry>> {
        if !dir.is_dir() {
            return None;
        }

        if dir.DIR_FstClusLO == 2 {
            return Some(self.list_root().await);
        }

        // read all clusters of the directory
        let mut entries = Vec::new();
        let mut cluster = dir.DIR_FstClusLO;

        loop {
            let addr = self.cluster_addr(cluster);
            let mut buf = [0u8; 512];
            IDE.read(addr, &mut buf).await;

            for i in 0..(512 / DIR_ENTRY_SIZE) {
                let entry = DirEntry::new(<&[u8; 32]>::try_from(&buf[i * DIR_ENTRY_SIZE..(i + 1) * DIR_ENTRY_SIZE]).unwrap());
                if entry.DIR_Name.0[0] == 0x00 { // End of directory entries
                    return Some(entries);
                }
                if entry.DIR_Name.0[0] != 0xE5 { // Not deleted
                    entries.push(entry);
                }
            }

            cluster = match self.next_cluster(cluster).await {
                Some(c) => c,
                None => break,
            };
        }
        Some(entries)
    }

    pub async fn take_free_cluster(&self) -> Option<u16> {
        let mut buf = [0u8; 512];
        let fat_start = self.bpb.BPB_reserved_sec_cnt as usize;

        for i in fat_start..self.first_root_sector {
            IDE.read_sectors(i, 1, &mut buf).await;
            for j in (0..512).step_by(2) {
                let cl: u16 = (i - fat_start) as u16 * 256 + (j / 2) as u16;
                if cl == 2 {
                    continue;
                }
                let cluster_value = u16::from_le_bytes([buf[j], buf[j + 1]]);
                if cluster_value == 0x0000 { // Free cluster
                    buf[j] = 0xFF; // Mark as used
                    buf[j + 1] = 0xFF;
                    IDE.write_sectors(i, 1, &buf).await;
                    return Some(cl);
                }
            }
        }
        None
    }

    pub async fn free_cluster(&self, cluster: u16) -> Result<(), String> {
        let sector_index = cluster as usize * 2 / 512 + self.bpb.BPB_reserved_sec_cnt as usize;
        if sector_index >= self.first_root_sector {
            return Err("Cluster index out of bounds".to_string());
        }

        let mut buf = [0u8; 512];
        IDE.read_sectors(sector_index, 1, &mut buf).await;
        let offset = (cluster as usize * 2) % 512;

        buf[offset] = 0x00;
        buf[offset + 1] = 0x00;
        IDE.write_sectors(sector_index, 1, &buf).await;
        Ok(())
    }

    pub async fn link_clusters(&self, cluster: u16, next_cluster: u16) -> Result<(), String> {
        let sector_index = cluster as usize * 2 / 512 + self.bpb.BPB_reserved_sec_cnt as usize;
        if sector_index >= self.first_root_sector {
            return Err("Cluster index out of bounds".to_string());
        }

        let mut buf = [0u8; 512];
        IDE.read_sectors(sector_index, 1, &mut buf).await;
        let offset = (cluster as usize * 2) % 512;

        buf[offset] = next_cluster as u8;
        buf[offset + 1] = (next_cluster >> 8) as u8;
        IDE.write_sectors(sector_index, 1, &buf).await;
        Ok(())
    }

    pub async fn create_dir_entry_in_root(&self, name: &str, is_dir: bool) -> Result<DirEntry, String> {
        if name.is_empty() {
            return Err("Directory name cannot be empty".to_string());
        }

        if name.len() > 11 {
            return Err("Directory name too long".to_string());
        }

        let dir_name = if name.len() < 11 {
            format!("{:<11}", name).to_uppercase()
        } else {
            name.to_uppercase()
        };

        let other_entries = self.list_root().await;
        for entry in other_entries {
            if entry.DIR_Name.0 == SizedString::<11>::new(dir_name.as_bytes()) {
                return Err("Directory already exists".to_string());
            }
        }

        let fst_cluster = self.take_free_cluster().await.ok_or("No free cluster found")?;
        serial_println!("Allocated cluster: {}", fst_cluster);

        let entry = DirEntry {
            DIR_Name: SizedString::new(dir_name.as_bytes()),
            DIR_Attr: if is_dir { 0x10 } else { 0x20 }, // Directory or file attribute
            DIR_NTRes: 0,
            DIR_CrtTimeTenth: 0,
            DIR_CrtTime: 0,
            DIR_CrtDate: 0,
            DIR_LstAccDate: 0,
            DIR_FstClusHI: 0,
            DIR_WrtTime: 0,
            DIR_WrtDate: 0,
            DIR_FstClusLO: fst_cluster,
            DIR_FileSize: 0,
        };

        for i in self.first_root_sector..self.first_data_sector {
            let mut buf = [0u8; SECTOR_SIZE];
            IDE.read_sectors(i, 1, &mut buf).await;

            for j in (0..SECTOR_SIZE).step_by(DIR_ENTRY_SIZE) {
                if buf[j] == 0x00 { // Empty entry
                    unsafe { core::ptr::write(buf[j..j + DIR_ENTRY_SIZE].as_mut_ptr() as *mut DirEntry, entry) };
                    IDE.write_sectors(i, 1, &buf).await;
                    serial_println!("Created directory: {}", entry);
                    return Ok(entry);
                }
                // else {
                //     // print the already existing entry
                //     let existing_entry = DirEntry::new(&buf[j..j + DIR_ENTRY_SIZE]);
                //     serial_println!("Existing entry: {}", existing_entry);
                // }
            }
        }
        Err("No space in root directory".to_string())
    }

    pub async fn create_dir_entry(&self, directory: &DirEntry, name: &str, is_dir: bool) -> Result<DirEntry, String> {
        if name.is_empty() {
            return Err("Directory name cannot be empty".to_string());
        }

        if name.len() > 11 {
            return Err("Directory name too long".to_string());
        }

        let dir_name = if name.len() < 11 {
            format!("{:<11}", name).to_uppercase()
        } else {
            name.to_uppercase()
        };

        let other_entries = self.list_sub_directories(directory).await.ok_or("Failed to list subdirectories")?;
        for entry in other_entries {
            if entry.DIR_Name.0 == SizedString::<11>::new(dir_name.as_bytes()) {
                return Err("Directory already exists".to_string());
            }
        }

        let fst_cluster = self.take_free_cluster().await.ok_or("No free cluster found")?;
        serial_println!("Allocated cluster: {}", fst_cluster);

        let entry = DirEntry {
            DIR_Name: SizedString::new(dir_name.as_bytes()),
            DIR_Attr: if is_dir { 0x10 } else { 0x20 }, // Directory or file attribute
            DIR_NTRes: 0,
            DIR_CrtTimeTenth: 0,
            DIR_CrtTime: 0,
            DIR_CrtDate: 0,
            DIR_LstAccDate: 0,
            DIR_FstClusHI: 0,
            DIR_WrtTime: 0,
            DIR_WrtDate: 0,
            DIR_FstClusLO: fst_cluster,
            DIR_FileSize: 0,
        };

        let sector_index = directory.DIR_FstClusLO as usize;
        let addr = self.cluster_addr(sector_index as u16);
        for sector in 0..self.bpb.BPB_sec_per_clus as usize {
            let mut buf = [0u8; SECTOR_SIZE];
            IDE.read(addr + sector * SECTOR_SIZE, &mut buf).await;
            for i in (0..SECTOR_SIZE).step_by(DIR_ENTRY_SIZE) {
                if buf[i] == 0x00 { // Empty entry
                    unsafe { core::ptr::write(buf[i..i + DIR_ENTRY_SIZE].as_mut_ptr() as *mut DirEntry, entry) };
                    IDE.write(addr, &buf).await;
                    serial_println!("Created directory: {}", entry);
                    return Ok(entry);
                } else {
                    // print the already existing entry
                    let existing_entry = DirEntry::new(&buf[i..i + DIR_ENTRY_SIZE]);
                    serial_println!("Existing entry: {}", existing_entry);
                }
            }
        }
        Err("No space in directory".to_string())
    }

    pub async fn at(&self, index: u16) -> Option<DirEntry> {
        if index == 0 {
            return Some(self.root().await);
        }
        let addr = self.root_addr() + (index-1) as usize * DIR_ENTRY_SIZE;
        self.at_addr(addr).await
    }

    pub async fn at_addr(& self, addr: usize) -> Option<DirEntry> {
        let mut buf = [0u8; DIR_ENTRY_SIZE];
        IDE.read(addr, &mut buf).await;
        if buf[0] == 0 {
            None
        } else {
            Some(DirEntry::new(&buf))
        }
    }

    fn cluster_addr(&self, cluster: u16) -> usize {
        (cluster as usize - 2) * self.cluster_bytes() + self.first_data_sector * SECTOR_SIZE
    }

    pub async fn list_root(&self) -> Vec<DirEntry> {
        let mut entries = Vec::new();
        let mut index = 0u16;
        loop {
            if let Some(entry) = self.at(index).await {
                if entry.is_system() || entry.is_volume_id() {
                    index += 1;
                    continue;
                }
                if entry.DIR_Name.0[0] == 0x00 { // End of directory entries
                    break;
                }
                if entry.DIR_Name.0[0] != 0xE5 { // Not deleted
                    entries.push(entry);
                }
            } else {
                break;
            }
            index += 1;
        }
        entries
    }
}

impl DirEntry {
    pub fn new(b: &[u8]) -> Self {
        if b.len() != DIR_ENTRY_SIZE {
            panic!("DirEntry::new called with insufficient bytes");
        }
        unsafe { *(b.as_ptr() as *const Self) }
    }

    pub fn is_read_only(&self) -> bool {
        self.DIR_Attr & 0x01 != 0
    }

    pub fn is_hidden(&self) -> bool {
        self.DIR_Attr & 0x02 != 0
    }

    pub fn is_system(&self) -> bool {
        self.DIR_Attr & 0x04 != 0
    }

    pub fn is_volume_id(&self) -> bool {
        self.DIR_Attr & 0x08 != 0
    }

    pub fn is_dir(&self) -> bool {
        self.DIR_Attr & 0x10 != 0
    }

    pub fn is_archive(&self) -> bool {
        self.DIR_Attr & 0x20 != 0
    }
}

impl Display for DirEntry {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let is_dir = self.is_dir();
        let is_archive = self.is_archive();
        let is_read_only = self.is_read_only();
        let is_hidden = self.is_hidden();
        let is_system = self.is_system();
        let attributes = format!(
            "Attributes: {}{}{}{}{}",
            if is_dir { "D" } else { "-" },
            if is_archive { "A" } else { "-" },
            if is_read_only { "R" } else { "-" },
            if is_hidden { "H" } else { "-" },
            if is_system { "S" } else { "-" }
        );
        let size = if is_dir {
            "N/A".to_string()
        } else {
            let size = self.DIR_FileSize;
            size.to_string()
        };
        let cluster = self.DIR_FstClusLO;
        let cluster = if cluster == 0 {
            "N/A".to_string()
        } else {
            cluster.to_string()
        };
        write!(f, "{:?}\nAttributes: {}\nSize: {} bytes\nCluster: {}",
               self.DIR_Name, attributes, size, cluster)
    }
}