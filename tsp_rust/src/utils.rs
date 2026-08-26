use crate::adjency_matrix::AdjencyMatrix;
use std::{ io, };
use rand::{RngExt, seq::{SliceRandom}};

pub fn calc_path_cost(matrix: &AdjencyMatrix, path: &[usize], is_cycle: bool) -> io::Result<u32>{
    let mut sum = 0;

    for pair in path.windows(2) {
        sum += matrix.get_connection(pair[0], pair[1])?;
    }

    if is_cycle {
        sum += matrix.get_connection(path[path.len() - 1], path[0])?;
    }

    Ok(sum)
}

pub fn mutate_path(path: &mut [usize]) {
    if path.len() < 2 {
        return;
    }

    let mut rng = rand::rng();

    let first = rng.random_range(0..path.len());
    let mut second = rng.random_range(0..path.len());

    while first == second {
        second = rng.random_range(0..path.len());
    }

    path.swap(first, second);
}

pub fn create_random_path(vertices_amt: usize) -> Vec<usize>{
    let mut rng = rand::rng();
    let mut path: Vec<usize> = (0..vertices_amt).collect();
    path.shuffle(&mut rng);

    path
}