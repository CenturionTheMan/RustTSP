use std::fs::File;
use std::io::{self, BufRead};

use crate::adjency_matrix::AdjencyMatrix;

pub fn read_tsplib_file(file_path: &str) -> io::Result<AdjencyMatrix> {
    let file = File::open(file_path)?;
    let reader = io::BufReader::new(file);

    let mut matrix = None;
    let mut reading_edges = false;
    let mut number_cnt = 0;

    for line in reader.lines() {
        let line = line?;

        if let Some(value) = line.strip_prefix("DIMENSION:") {
            let dimension: usize = value
                .trim()
                .parse()
                .map_err(|_| io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid dimension",
                ))?;

            matrix = Some(AdjencyMatrix::new(dimension));
            continue;
        }

        if line.starts_with("EDGE_WEIGHT_SECTION") {
            if matrix.is_none() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "DIMENSION not found",
                ));
            }

            reading_edges = true;
            continue;
        }

        if line.starts_with("EOF") {
            break;
        }

        if !reading_edges {
            continue;
        }

        let matrix = match matrix.as_mut() {
            Some(matrix) => matrix,
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "DIMENSION not found",
                ));
            }
        };

        for part in line.split_whitespace() {
            let value: u32 = part
                .parse()
                .map_err(|_| io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid edge weight",
                ))?;
            
            let x = number_cnt / matrix.dimention;
            let y = number_cnt % matrix.dimention;
            
            matrix.set_connection(x, y, value)?;
            number_cnt += 1;
        }

    }

    matrix.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "DIMENSION not found",
        )
    })
}