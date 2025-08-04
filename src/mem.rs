#[derive(Debug, Clone)]
pub struct Memory {
    base_addr: u32,
    data: Vec<u8>,
}

impl Memory {
    pub fn new(base_addr: u32, size: u32) -> Self {
        Memory {
            base_addr,
            data: vec![0; size as usize],
        }
    }

    pub fn reset(&mut self) {
        self.data.fill(0);
    }

    pub fn load_image(&mut self, img: &str) {
        use std::fs::File;
        use std::io::Read;
        self.reset();
        let mut file = File::open(img).expect("Failed to open image file");
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)
            .expect("Failed to read image file");
        if buffer.len() > self.data.len() {
            panic!("Image file too large for memory: {} bytes", buffer.len());
        }
        self.data[..buffer.len()].copy_from_slice(&buffer);
    }

    fn guest_to_host(&self, address: u32) -> u32 {
        if address < self.base_addr || address >= self.base_addr + self.data.len() as u32 {
            panic!("Memory access out of bounds: {address:#010x}");
        }
        address - self.base_addr
    }

    pub fn vread(&self, vaddr: u32, len: u32) -> u32 {
        // TODO:
        let paddr = vaddr;
        self.pread(paddr, len)
    }

    pub fn vwrite(&mut self, vaddr: u32, len: u32, value: u32) {
        // TODO:
        let paddr = vaddr;
        self.pwrite(paddr, len, value);
    }

    pub fn pread(&self, paddr: u32, len: u32) -> u32 {
        let haddr = self.guest_to_host(paddr);
        match len {
            1 => self.data[haddr as usize] as u32,
            2 => self.data[haddr as usize] as u32 | (self.data[(haddr + 1) as usize] as u32) << 8,
            4 => {
                self.data[haddr as usize] as u32
                    | (self.data[(haddr + 1) as usize] as u32) << 8
                    | (self.data[(haddr + 2) as usize] as u32) << 16
                    | (self.data[(haddr + 3) as usize] as u32) << 24
            }
            _ => panic!("Unsupported read length: {len}"),
        }
    }

    pub fn pwrite(&mut self, paddr: u32, len: u32, value: u32) {
        let haddr = self.guest_to_host(paddr);
        match len {
            1 => {
                self.data[haddr as usize] = (value & 0xFF) as u8;
            }
            2 => {
                self.data[haddr as usize] = (value & 0xFF) as u8;
                self.data[(haddr + 1) as usize] = ((value >> 8) & 0xFF) as u8;
            }
            4 => {
                self.data[haddr as usize] = (value & 0xFF) as u8;
                self.data[(haddr + 1) as usize] = ((value >> 8) & 0xFF) as u8;
                self.data[(haddr + 2) as usize] = ((value >> 16) & 0xFF) as u8;
                self.data[(haddr + 3) as usize] = ((value >> 24) & 0xFF) as u8;
            }
            _ => panic!("Unsupported write length: {len}"),
        }
    }
}
