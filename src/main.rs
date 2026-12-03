use std::env;
use std::ffi::CStr;
use std::fs;
use std::process::ExitCode;

#[derive(Default)]
struct ElfHeaderInfo {
    /// Fields of ident contain the identification of the ELF file
    /// magic [0..3]: magic number
    /// class [4]: 32 or 64 bit
    /// data [5]: little endian or big endian
    /// version [6]: should be set to 1, ELF version
    /// os_abi[7]: Identifies the operating system
    /// abi_version[8]: Identifies the target abi
    /// pad[9..16]: reserved bytes
    e_ident: [u8; 16],
    /// identifies the object file type
    e_type: u16,
    /// machine type, like AMD, Motorola, etc
    e_machine: u16,
    /// should be set to 1, the original version of ELF
    e_version: u32,
    /// depends of the target architecture
    e_flags: u32,
    /// Size of this header
    e_ehsize: u16,
    /// size of the program header table entry
    e_phentsize: u16,
    /// number of entries in the program header table
    e_phnum: u16,
    /// size of the section header table entry
    e_shentsize: u16,
    /// number of entries in the section hader table
    e_shnum: u16,
    /// index of the section header table entry for section names
    e_shstrndx: u16,
}

struct ElfHeader32 {
    info: ElfHeaderInfo,
    e_entry: u32,
    /// start of the program header table
    e_phoff: u32,
    /// start of the section header table
    e_shoff: u32,
}

struct ElfHeader64 {
    info: ElfHeaderInfo,
    /// entry point for process start
    e_entry: u64,
    /// start of the program header table
    e_phoff: u64,
    /// start of the section header table
    e_shoff: u64,
}

enum ElfHeader {
    Elf32(ElfHeader32),
    Elf64(ElfHeader64),
}

impl ElfHeader {
    fn ident(&self) -> &[u8; 16] {
        match self {
            ElfHeader::Elf32(hdr) => &hdr.info.e_ident,
            ElfHeader::Elf64(hdr) => &hdr.info.e_ident,
        }
    }

    fn is_valid(&self) -> bool {
        &self.info().e_ident[0..4] == b"\x7fELF"
    }

    fn os_abi(&self) -> String {
        match self.ident()[7] {
            0x00 => "System V".to_string(),
            0x03 => "Linux".to_string(),
            other => format!("Other ({other:#x})"),
        }
    }

    fn info(&self) -> &ElfHeaderInfo {
        match self {
            ElfHeader::Elf32(hdr) => &hdr.info,
            ElfHeader::Elf64(hdr) => &hdr.info,
        }
    }

    fn e_type(&self) -> String {
        let _type = match self {
            ElfHeader::Elf32(hdr) => hdr.info.e_type,
            ElfHeader::Elf64(hdr) => hdr.info.e_type,
        };

        match _type {
            0x00 => "ET_NONE".to_string(),
            0x01 => "ET_REL".to_string(),
            0x02 => "ET_EXEC".to_string(),
            0x03 => "ET_DYN (Position-Independent Executable file)".to_string(),
            0x04 => "ET_CORE".to_string(),
            0xFE00..=0xFEFF => {
                if _type == 0xff20 {
                    "Livepatch (OS specific)".to_string()
                } else {
                    "ET_LOOS..ET_HIOS (OS specific)".to_string()
                }
            }
            0xFF00..=0xFFFF => "ER_LOPROC..ET_HIPROC".to_string(),
            other => format!("UNKNOWN ({other:#x})"),
        }
    }

    fn from(data: &[u8]) -> Self {
        let mut ident: [u8; 16] = [0u8; 16];
        ident.copy_from_slice(&data[..0x10]);

        let is_le: bool = ident[0x05] == 1;

        let mut info = ElfHeaderInfo {
            e_ident: ident,
            e_type: get_u16(is_le, &data[0x10..0x12]),
            e_machine: get_u16(is_le, &data[0x12..0x14]),
            e_version: get_u32(is_le, &data[0x14..0x18]),
            ..Default::default()
        };

        let is64 = ident[4] == 2;

        if is64 == true {
            info.e_flags = get_u32(is_le, &data[0x30..0x34]);
            info.e_ehsize = get_u16(is_le, &data[0x34..0x36]);
            info.e_phentsize = get_u16(is_le, &data[0x36..0x38]);
            info.e_phnum = get_u16(is_le, &data[0x38..0x3A]);
            info.e_shentsize = get_u16(is_le, &data[0x3A..0x3C]);
            info.e_shnum = get_u16(is_le, &data[0x3C..0x3E]);
            info.e_shstrndx = get_u16(is_le, &data[0x3E..0x40]);
        } else {
            info.e_flags = get_u32(is_le, &data[0x24..0x28]);
            info.e_ehsize = get_u16(is_le, &data[0x28..0x2A]);
            info.e_phentsize = get_u16(is_le, &data[0x2A..0x2C]);
            info.e_phnum = get_u16(is_le, &data[0x2C..0x2E]);
            info.e_shentsize = get_u16(is_le, &data[0x2E..0x30]);
            info.e_shnum = get_u16(is_le, &data[0x30..0x32]);
            info.e_shstrndx = get_u16(is_le, &data[0x32..0x34]);
        }

        if ident[4] == 2 {
            ElfHeader::Elf64(ElfHeader64 {
                info: info,
                e_entry: get_u64(is_le, &data[0x18..0x20]),
                e_phoff: get_u64(is_le, &data[0x20..0x28]),
                e_shoff: get_u64(is_le, &data[0x28..0x30]),
            })
        } else {
            ElfHeader::Elf32(ElfHeader32 {
                info: info,
                e_entry: get_u32(is_le, &data[0x18..0x1C]),
                e_phoff: get_u32(is_le, &data[0x1C..0x20]),
                e_shoff: get_u32(is_le, &data[0x20..0x24]),
            })
        }
    }

    fn is_64bit(&self) -> bool {
        match self {
            ElfHeader::Elf64(_) => true,
            _ => false,
        }
    }

    fn is_little_endian(&self) -> bool {
        self.ident()[5] == 1
    }

    /// Here we return u64 for both 32 and 64 bit because it's the bigger type
    fn e_entry(&self) -> u64 {
        match self {
            ElfHeader::Elf32(hdr) => hdr.e_entry as u64,
            ElfHeader::Elf64(hdr) => hdr.e_entry,
        }
    }

    /// Here we return u64 for both 32 and 64 bit because it's the bigger type
    fn e_phoff(&self) -> u64 {
        match self {
            ElfHeader::Elf32(hdr) => hdr.e_phoff as u64,
            ElfHeader::Elf64(hdr) => hdr.e_phoff,
        }
    }

    /// Here we return u64 for both 32 and 64 bit because it's the bigger type
    fn e_shoff(&self) -> u64 {
        match self {
            ElfHeader::Elf32(hdr) => hdr.e_shoff as u64,
            ElfHeader::Elf64(hdr) => hdr.e_shoff,
        }
    }

    fn print_info(&self) {
        println!("ELF file: first bytes {:02x?}", &self.ident()[0..3]);
        println!("{}bit format", if self.is_64bit() { "64" } else { "32" });
        println!(
            "{} endian",
            if self.is_little_endian() {
                "little"
            } else {
                "big"
            }
        );
        println!("OS ABI: {}", self.os_abi());
        println!("Object type: {}", self.e_type());
        println!("Size of this ELF header: {}", self.info().e_ehsize);
        println!("Program start offset: {}", self.e_entry());
        println!("Size of a program header: {}", self.info().e_phentsize);
        println!("Offset of program headers: {}", self.e_phoff());
        println!("Number of program headers: {}", self.info().e_phnum);
        println!("Size of a section header: {}", self.info().e_shentsize);
        println!("Offset of section headers: {}", self.e_shoff());
        println!("Number of section headers: {}", self.info().e_shnum);
        println!("ISA: {:#x}", self.info().e_machine);
        println!("Version: {:#x}", self.info().e_version);
        println!("Flags: {:#x}", self.info().e_flags);
        println!(
            "Section header table index entry to section names: {}",
            self.info().e_shstrndx
        );
    }
}

fn get_u16(is_little_endian: bool, data: &[u8]) -> u16 {
    let bytes: [u8; 2] = data.try_into().expect("Expected a 2 byte slice to convert");
    if is_little_endian {
        u16::from_le_bytes(bytes)
    } else {
        u16::from_be_bytes(bytes)
    }
}

fn get_u32(is_little_endian: bool, data: &[u8]) -> u32 {
    let bytes: [u8; 4] = data
        .try_into()
        .expect("Expected a 4 bytes slice to convert");

    if is_little_endian {
        u32::from_le_bytes(bytes)
    } else {
        u32::from_be_bytes(bytes)
    }
}

fn get_u64(is_le: bool, data: &[u8]) -> u64 {
    let bytes: [u8; 8] = data
        .try_into()
        .expect("Expected a 4 bytes slide to convert");

    if is_le {
        u64::from_le_bytes(bytes)
    } else {
        u64::from_be_bytes(bytes)
    }
}

#[derive(Default)]
struct SectionHeaderInfo {
    /// An offset to a string in the .shstrtab
    sh_name: u32,
    sh_type: u32,
    sh_link: u32,
    sh_info: u32,
}

struct SectionHeader32 {
    info: SectionHeaderInfo,
    sh_flags: u32,
    sh_addr: u32,
    sh_offset: u32,
    sh_size: u32,
    sh_addralign: u32,
    sh_entsize: u32,
}

struct SectionHeader64 {
    info: SectionHeaderInfo,
    sh_flags: u64,
    sh_addr: u64,
    sh_offset: u64,
    sh_size: u64,
    sh_addralign: u64,
    sh_entsize: u64,
}

enum SectionHeader {
    Section32(SectionHeader32),
    Section64(SectionHeader64),
}

impl SectionHeader {
    fn info(&self) -> &SectionHeaderInfo {
        match self {
            SectionHeader::Section32(hdr) => &hdr.info,
            SectionHeader::Section64(hdr) => &hdr.info,
        }
    }

    fn sh_type(&self) -> String {
        match self.info().sh_type {
            0x0 => "Unused (SHT_NULL)".to_string(),
            0x1 => "Program data (SHT_PROGBITS)".to_string(),
            0x2 => "Symbol table (SHT_SYMTAB)".to_string(),
            0x3 => "String table (SHT_STRTAB)".to_string(),
            0x4 => "Relocation with addends (SHT_RELA)".to_string(),
            other => format!("Other {other}"),
        }
    }

    /// The data gathering always uses fixed offsets because the slice argument
    /// always points to the start of a section
    fn from(hdr: &ElfHeader, data: &[u8]) -> Self {
        let is_le: bool = hdr.is_little_endian();

        let mut info = SectionHeaderInfo {
            sh_name: get_u32(is_le, &data[0x00..0x04]),
            sh_type: get_u32(is_le, &data[0x04..0x08]),
            ..Default::default()
        };

        if hdr.is_64bit() {
            info.sh_link = get_u32(is_le, &data[0x28..0x2C]);
            info.sh_info = get_u32(is_le, &data[0x2C..0x30]);
        } else {
            info.sh_link = get_u32(is_le, &data[0x18..0x1C]);
            info.sh_info = get_u32(is_le, &data[0x1C..0x20]);
        }

        if hdr.is_64bit() {
            SectionHeader::Section64(SectionHeader64 {
                info: info,
                sh_flags: get_u64(is_le, &data[0x08..0x10]),
                sh_addr: get_u64(is_le, &data[0x10..0x18]),
                sh_offset: get_u64(is_le, &data[0x18..0x20]),
                sh_size: get_u64(is_le, &data[0x20..0x28]),
                sh_addralign: get_u64(is_le, &data[0x30..0x38]),
                sh_entsize: get_u64(is_le, &data[0x38..0x40]),
            })
        } else {
            SectionHeader::Section32(SectionHeader32 {
                info: info,
                sh_flags: get_u32(is_le, &data[0x08..0x0C]),
                sh_addr: get_u32(is_le, &data[0x0C..0x10]),
                sh_offset: get_u32(is_le, &data[0x10..0x14]),
                sh_size: get_u32(is_le, &data[0x14..0x18]),
                sh_addralign: get_u32(is_le, &data[0x20..0x24]),
                sh_entsize: get_u32(is_le, &data[0x24..0x28]),
            })
        }
    }

    /// Here we return u64 for both 32 and 64 bit because it's the bigger type
    fn sh_flags(&self) -> u64 {
        match self {
            SectionHeader::Section32(hdr) => hdr.sh_flags as u64,
            SectionHeader::Section64(hdr) => hdr.sh_flags,
        }
    }

    /// Here we return u64 for both 32 and 64 bit because it's the bigger type
    fn sh_addr(&self) -> u64 {
        match self {
            SectionHeader::Section32(hdr) => hdr.sh_addr as u64,
            SectionHeader::Section64(hdr) => hdr.sh_addr,
        }
    }

    /// Here we return u64 for both 32 and 64 bit because it's the bigger type
    fn sh_offset(&self) -> u64 {
        match self {
            SectionHeader::Section32(hdr) => hdr.sh_offset as u64,
            SectionHeader::Section64(hdr) => hdr.sh_offset,
        }
    }

    /// Here we return u64 for both 32 and 64 bit because it's the bigger type
    fn sh_size(&self) -> u64 {
        match self {
            SectionHeader::Section32(hdr) => hdr.sh_size as u64,
            SectionHeader::Section64(hdr) => hdr.sh_size,
        }
    }

    /// Here we return u64 for both 32 and 64 bit because it's the bigger type
    fn sh_addralign(&self) -> u64 {
        match self {
            SectionHeader::Section32(hdr) => hdr.sh_addralign as u64,
            SectionHeader::Section64(hdr) => hdr.sh_addralign,
        }
    }

    /// Here we return u64 for both 32 and 64 bit because it's the bigger type
    fn sh_entsize(&self) -> u64 {
        match self {
            SectionHeader::Section32(hdr) => hdr.sh_entsize as u64,
            SectionHeader::Section64(hdr) => hdr.sh_entsize,
        }
    }

    #[allow(dead_code)]
    fn print_info(&self) {
        println!(
            "Section name: {:#x}, type: {}, flags: {:#x}, addr: {:#x}, offset in image: {:#x},",
            self.info().sh_name,
            self.sh_type(),
            self.sh_flags(),
            self.sh_addr(),
            self.sh_offset(),
        );
        println!(
            "\tsize: {}, link index: {}, info {}, addr align: {}, entsize: {}",
            self.sh_size(),
            self.info().sh_link,
            self.info().sh_info,
            self.sh_addralign(),
            self.sh_entsize()
        );
        println!();
    }

    fn print_info_with_name(&self, data: &[u8]) {
        println!(
            "{}: ({:#x}), type: {}, flags: {:#x}, addr: {:#x}, offset in image: {:#x},",
            self.get_sh_name(data),
            self.info().sh_name,
            self.sh_type(),
            self.sh_flags(),
            self.sh_addr(),
            self.sh_offset(),
        );
        println!(
            "\tsize: {}, link index: {}, info {}, addr align: {}, entsize: {}",
            self.sh_size(),
            self.info().sh_link,
            self.info().sh_info,
            self.sh_addralign(),
            self.sh_entsize()
        );
        println!();
    }

    fn get_sh_name(&self, strtab: &[u8]) -> String {
        // Get the start position using the sh_name as offset
        let Some(sh_offset) = strtab.get(self.info().sh_name as usize..) else {
            return String::from("<out of bounds>");
        };

        // The names inside strtab are separated by a NUL charater, so read of
        // charaters until NUL is reached
        let Ok(cstr) = CStr::from_bytes_until_nul(sh_offset) else {
            return String::from("<missing NUL>");
        };

        if cstr.count_bytes() == 0 {
            return String::from("<empty>");
        }

        match cstr.to_str() {
            Ok(name) => String::from(name),
            Err(_) => String::from("Invalid name"),
        }
    }
}

struct SectionHeaders {
    entries: Vec<SectionHeader>,
    sec_names_index: u16,
}

impl SectionHeaders {
    /// This method takes a slice to all the section headers, and calls
    /// SectionHeader::from for each section entry using the offsets
    fn from(hdr: &ElfHeader, data: &[u8]) -> Self {
        let mut hdrs: Vec<SectionHeader> = vec![];
        let mut cur_sec = 0;
        let mut sec_desc_idx = 0;

        while cur_sec < hdr.info().e_shnum {
            let start = cur_sec * hdr.info().e_shentsize;
            let end = start + hdr.info().e_shentsize;

            let src_hdr = SectionHeader::from(hdr, &data[start as usize..end as usize]);

            if cur_sec == hdr.info().e_shstrndx {
                sec_desc_idx = cur_sec;
            }

            hdrs.push(src_hdr);
            cur_sec += 1;
        }

        Self {
            entries: hdrs,
            sec_names_index: sec_desc_idx,
        }
    }

    fn print_info(&self, data: &[u8]) {
        println!("Sections headers");

        let strtab_sec = self.entries.get(self.sec_names_index as usize).unwrap();
        let strdata: &[u8] = &data[strtab_sec.sh_offset() as usize..];

        for (idx, entry) in self.entries.iter().enumerate() {
            print!("[{idx}] ");
            entry.print_info_with_name(&strdata);
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("Usage: {} <path/to/file>", &args[0]);
        println!("Expected a path as argument. Aborting");
        return ExitCode::FAILURE;
    }

    let file_path = &args[1];
    let Ok(data) = fs::read(file_path) else {
        println!("Count not read file the ELF file {file_path}");
        return ExitCode::FAILURE;
    };

    println!("Parsing file {file_path}");
    let header = ElfHeader::from(&data);

    if !header.is_valid() {
        println!("This is not an ELF file");
        return ExitCode::FAILURE;
    }

    header.print_info();

    let sec_end: usize = header.info().e_shnum as usize * header.info().e_shentsize as usize
        + header.e_shoff() as usize;

    let section_headers = SectionHeaders::from(&header, &data[header.e_shoff() as usize..sec_end]);
    section_headers.print_info(&data);

    ExitCode::SUCCESS
}
