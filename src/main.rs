use std::fs;
use std::process::ExitCode;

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
    e_type: [u8; 2],
    /// machine type, like AMD, Motorola, etc
    e_machine: [u8; 2],
    /// should be set to 1, the original version of ELF
    e_version: [u8; 4],
}

impl ElfHeader {
    fn is_valid(&self) -> bool {
        self.e_ident[0] == 0x7f
            && self.e_ident[1] == 0x45
            && self.e_ident[2] == 0x4c
            && self.e_ident[3] == 0x46
    }

    /*
    #[warn(unused)]
    fn is_32bit(&self) -> bool {
        self.e_ident[4] == 1
    }
    */

    fn is_64bit(&self) -> bool {
        self.e_ident[4] == 2
    }

    fn is_little_endian(&self) -> bool {
        self.e_ident[5] == 1
    }

    /*
    #[warn(unused)]
    fn is_big_endian(&self) -> bool {
        self.e_ident[5] == 2
    }
    */

    fn from(data: &[u8]) -> Self {
        let mut ident: [u8; 16] = [0u8; 16];
        ident.copy_from_slice(&data[..=0xF]);

        Self {
            e_ident: ident,
            e_type: [data[0x10], data[0x11]],
            e_machine: [data[0x12], data[0x13]],
            e_version: [data[0x14], data[0x15], data[0x16], data[0x17]],
        }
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
