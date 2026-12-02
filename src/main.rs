use std::env;
use std::fs;
use std::process::ExitCode;

// FIXME: implement a Macro or other thing in the first part of this struct,
// so this can be used as base for other 32 and 64 structs
// FIXME: add support for 32bit structs
struct ElfHeader {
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
    /// 64bit specific. FIXME: adapt to 32bit later
    /// entry point for process start
    e_entry: u64,
    /// start of the program header table
    e_phoff: u64,
    /// start of the section header table
    e_shoff: u64,
    /// agnostic code, can be used for both 32 and 64 bit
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

impl ElfHeader {
    fn is_valid(&self) -> bool {
        self.e_ident[0] == 0x7f
            && self.e_ident[1] == 0x45
            && self.e_ident[2] == 0x4c
            && self.e_ident[3] == 0x46
    }

    fn is_64bit(&self) -> bool {
        self.e_ident[4] == 2
    }

    fn is_little_endian(&self) -> bool {
        self.e_ident[5] == 1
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

    fn from(data: &[u8]) -> Self {
        let mut ident: [u8; 16] = [0u8; 16];
        ident.copy_from_slice(&data[..0x10]);

        // Checking the field in ident to verify if the binary is little endian
        // or big endian
        let is_le: bool = ident[0x05] == 1;

        // Copied the by offsets following the spec
        Self {
            e_ident: ident,
            e_type: Self::get_u16(is_le, &data[0x10..0x12]),
            e_machine: Self::get_u16(is_le, &data[0x12..0x14]),
            e_version: Self::get_u32(is_le, &data[0x14..0x18]),
            e_entry: Self::get_u64(is_le, &data[0x18..0x20]),
            e_phoff: Self::get_u64(is_le, &data[0x20..0x28]),
            e_shoff: Self::get_u64(is_le, &data[0x28..0x30]),
            e_flags: Self::get_u32(is_le, &data[0x30..0x34]),
            e_ehsize: Self::get_u16(is_le, &data[0x34..0x36]),
            e_phentsize: Self::get_u16(is_le, &data[0x36..0x38]),
            e_phnum: Self::get_u16(is_le, &data[0x38..0x3A]),
            e_shentsize: Self::get_u16(is_le, &data[0x3A..0x3C]),
            e_shnum: Self::get_u16(is_le, &data[0x3C..0x3E]),
            e_shstrndx: Self::get_u16(is_le, &data[0x3E..0x40]),
        }
    }

    fn e_type(&self) -> String {
        match self.e_type {
            0x00 => "ET_NONE".to_string(),
            0x01 => "ET_REL".to_string(),
            0x02 => "ET_EXEC".to_string(),
            0x03 => "ET_DYN (Position-Independent Executable file)".to_string(),
            0x04 => "ET_CORE".to_string(),
            0xFE00..=0xFEFF => {
                if self.e_type == 0xff20 {
                    "Livepatch (OS specific)".to_string()
                } else {
                    "ET_LOOS..ET_HIOS (OS specific)".to_string()
                }
            }
            0xFF00..=0xFFFF => "ER_LOPROC..ET_HIPROC".to_string(),
            other => format!("UNKNOWN ({other:#x})"),
        }
    }

    fn os_abi(&self) -> String {
        match self.e_ident[7] {
            0x00 => "System V".to_string(),
            0x03 => "Linux".to_string(),
            other => format!("Other ({other:#x})"),
        }
    }

    fn print_info(&self) {
        println!("ELF file: first bytes {:02x?}", &self.e_ident[0..3]);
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
        println!("Object type: {} ({:#x})", self.e_type(), self.e_type);
        println!("Size of this ELF header: {}", self.e_ehsize);
        println!("Program start offset: {}", self.e_entry);
        println!("Size of a program header: {:#x}", self.e_phentsize);
        println!("Offset of program headers: {:#x}", self.e_phoff);
        println!("Number of program headers: {}", self.e_phnum);
        println!("Size of a section header: {:#x}", self.e_shentsize);
        println!("Offset of section headers: {:#x}", self.e_shoff);
        println!("Number of section headers: {}", self.e_shnum);
        println!("ISA: {:#x}", self.e_machine);
        println!("Version: {:#x}", self.e_version);
        println!("Flags: {:#x}", self.e_flags);
        println!(
            "Section header table index entry to section names: {:#x}",
            self.e_shstrndx
        );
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
    let data: Vec<u8> = match fs::read(file_path) {
        Ok(fdata) => fdata,
        Err(_) => {
            println!("Count not read file the ELF file {file_path}");
            return ExitCode::FAILURE;
        }
    };

    println!("Parsing file {file_path}");
    let header = ElfHeader::from(&data);

    if !header.is_valid() {
        println!("This is not an ELF file");
        return ExitCode::FAILURE;
    }

    header.print_info();

    ExitCode::SUCCESS
}
