use std::io;

pub struct AdjencyMatrix {
    pub dimention: usize,
    data_holder: Vec<u32>
}

impl AdjencyMatrix {
    pub fn new(dim: usize) -> Self {
        Self { dimention: dim, data_holder: vec![u32::MAX; dim*dim] }
    }

    pub fn set_connection(&mut self, from: usize, to: usize, value: u32) -> io::Result<()> {
        if from >= self.dimention || to >= self.dimention {
            return Err(io::Error::new(io::ErrorKind::InvalidData,format!("Index not found: from={}, to={}, dimension={}", from, to, self.dimention)));
        }
        
        let index = from * self.dimention + to; 

        self.data_holder[index] = value;

        Ok(())
    }

    pub fn get_connection(&self, from: usize, to: usize) -> io::Result<u32> {
        if from >= self.dimention || to >= self.dimention {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Index not found"));
        }
        let index = from * self.dimention + to; 

        Ok(self.data_holder[index])
    }

    pub fn print(&self) {
    for x in 0..self.dimention {
        for y in 0..self.dimention {
            print!("{}\t", self.get_connection(x, y).unwrap());
        }

        println!();
    }
}
}
