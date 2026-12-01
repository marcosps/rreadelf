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
    e_machine: [u8; 2],
    /// should be set to 1, the original version of ELF
    e_version: [u8; 4],
    /// 64bit specific. FIXME: adapt to 32bit later
    /// entry point for process start
    e_entry: [u8; 8],
    /// start of the program header table
    e_phoff: [u8; 8],
    /// start of the section header table
    e_shoff: [u8; 8],
    /// agnostic code, can be used for both 32 and 64 bit
    /// depends of the target architecture
    e_flags: u32,
    /// Size of this section header
    e_ehsize: u16,
    /// size of the program heaer table entry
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

    fn from(data: &[u8]) -> Self {
        let mut ident: [u8; 16] = [0u8; 16];
        ident.copy_from_slice(&data[..=0xF]);

        // Checking the field in ident to verify if the binary is little endian
        // or big endian
        let is_le: bool = ident[0x05] == 1;

        // Copied the by offsets following the spec
        let obj = Self {
            e_ident: ident,
            e_type: Self::get_u16(is_le, &data[0x10..0x12]),
            e_machine: [data[0x12], data[0x13]],
            e_version: [data[0x14], data[0x15], data[0x16], data[0x17]],
            e_entry: [
                data[0x18], data[0x19], data[0x1A], data[0x1B], data[0x1C], data[0x1D], data[0x1E],
                data[0x1F],
            ],
            e_phoff: [
                data[0x20], data[0x21], data[0x22], data[0x23], data[0x24], data[0x25], data[0x26],
                data[0x27],
            ],
            e_shoff: [
                data[0x28], data[0x29], data[0x2A], data[0x2B], data[0x2C], data[0x2D], data[0x2E],
                data[0x2F],
            ],
            e_flags: 0,
            e_ehsize: 0,
            e_phentsize: 0,
            e_phnum: 0,
            e_shentsize: 0,
            e_shnum: 0,
            e_shstrndx: 0,
        };

        obj.e_flags = obj.get_u32(&[data[0x30], data[0x31], data[0x32], data[0x33]]);
        obj.e_ehsize = obj.get_u16(&[data[0x34], data[0x35]]);
        obj.e_phentsize = obj.get_u16(&[data[0x36], data[0x37]]);
        obj.e_phnum = obj.get_u16(&[data[0x38], data[0x39]]);
        obj.e_shentsize = obj.get_u16(&[data[0x3A], data[0x3B]]);
        obj.e_shnum = obj.get_u16(&[data[0x3C], data[0x3D]]);
        obj.e_shstrndx = obj.get_u16(&[data[0x3E], data[0x3F]]);

        obj
    }

    fn print_info(&self) {
        println!("ELF file: first bytes {:02x?}", &self.e_ident[0..3]);
        println!("{}bit", if self.is_64bit() { "64" } else { "32" });
        println!(
            "{} endian",
            if self.is_little_endian() {
                "little"
            } else {
                "big"
            }
        );
        println!("Number of program headers: {}", self.e_phnum);
        println!("Number of section headers: {}", self.e_shnum);
    }
}

fn main() -> ExitCode {
    // FIXME: Receive the path from argv
    let data: Vec<u8> = match fs::read("/home/mpdesouza/ls") {
        Ok(fdata) => fdata,
        Err(_) => {
            println!("Count not read file the ELF file");
            return ExitCode::FAILURE;
        }
    };

    let header = ElfHeader::from(&data);

    if !header.is_valid() {
        println!("This is not an ELF file");
        return ExitCode::FAILURE;
    }

    header.print_info();

    ExitCode::SUCCESS
}
