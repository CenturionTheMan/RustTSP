use std::{io};

use crate::{adjency_matrix::AdjencyMatrix, utils::{calc_path_cost, create_random_path, mutate_path}};

use rand::{RngExt};


pub fn find_shortest_path(matrix: &AdjencyMatrix, init_temp: f32, alpha: f32, min_temp: f32) -> io::Result<Vec<usize>> {
    let mut path = create_random_path(matrix.dimention);
    let mut cost = calc_path_cost(&matrix, &path, true)?;

    let mut best_path = path.clone();
    let mut best_cost = cost;

    let mut temp = init_temp;

    let mut rng = rand::rng();

    while temp > min_temp {
        let mut new_path = path.clone();
        mutate_path(&mut new_path); 
        let new_cost = calc_path_cost(&matrix, &new_path, true)?;

        if new_cost < cost {
            cost = new_cost;
            path = new_path;
        }
        else {
            let probability = calc_probability(temp, cost, new_cost);
            let random_num = rng.random();
            
            if probability > random_num {
                cost = new_cost;
                path = new_path;
            }
        }

        if best_cost > cost {
            best_cost = cost;
            best_path = path.clone();
        }

        println!("BEST: {}, COST: {}, T: {:.2e}, ", best_cost, cost, temp);

        temp *= alpha;
    }

    Ok(best_path)
}


fn calc_probability(temp: f32, current_cost: u32, new_cost: u32) -> f32{
    let delta_minus  =  current_cost as f32 - new_cost as f32;
    let power = delta_minus / temp;
    power.exp()
}

