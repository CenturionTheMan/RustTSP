use std::io::{self};
use crate::{adjency_matrix::AdjencyMatrix, utils::{calc_path_cost, create_random_path, mutate_path}};
use rand::{RngExt, seq::{IndexedRandom}};

#[derive(Clone)]
struct Solution {
    path: Vec<usize>,
    cost: u32
}

impl Solution {
    pub fn new(matrix: &AdjencyMatrix, path: Vec<usize>) -> io::Result<Self> {
        let cost = calc_path_cost(matrix, &path, true)?;
        let instance = Self { path, cost: cost };
        Ok(instance)
    }
}

fn create_initial_population(matrix: &AdjencyMatrix, size: u32) -> io::Result<Vec<Solution>> {
    let mut solutions: Vec<Solution> = Vec::new();
    for _ in 0..size {
        let path = create_random_path(matrix.dimention);
        let solution = Solution::new(matrix, path)?;
        solutions.push(solution);
    }
    Ok(solutions)
}

fn tournament_selection(population: &Vec<Solution>, tournament_size: usize) -> io::Result<Vec<Solution>> {
    let mut selected_pop: Vec<Solution> = Vec::with_capacity(population.len());

    if tournament_size > population.len() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Tournamnet size is bigger than population size"));
    }

    let mut rng = rand::rng();

    while selected_pop.len() < population.len() {
        let best_in_tournament = population
            .sample(&mut rng, tournament_size)
            .min_by_key(|s| s.cost);

        match best_in_tournament {
            Some(s) => { selected_pop.push(s.clone()) },
            None => { return Err(io::Error::new(io::ErrorKind::Deadlock, "Can't find best path in window"))}
        }
    }
    Ok(selected_pop)
}

fn join_solutions(first: &Vec<usize>, second: &Vec<usize>) -> Vec<usize> {
    let n = first.len();
    let pivot = n / 2;
    let mut used = vec![false; n];
    let mut new_solution: Vec<usize> = Vec::with_capacity(n);

    for &v in first.iter().take(pivot) {
        new_solution.push(v);
        used[v] = true;
    }

    for &v in second.iter() {
        if new_solution.len() == n { break; }
        if !used[v] {
            new_solution.push(v);
            used[v] = true;
        }
    }

    if new_solution.len() < n {
        for &v in first.iter() {
            if new_solution.len() == n { break; }
            if !used[v] {
                new_solution.push(v);
                used[v] = true;
            }
        }
    }

    new_solution
}


fn crossing(matrix: &AdjencyMatrix, population: &Vec<Solution>) -> io::Result<Vec<Solution>> {
    let mut crossed_pop: Vec<Solution> = Vec::with_capacity(population.len());
    
    for pair in population.chunks(2) {
        if pair.len() < 2 {
            crossed_pop.push(pair[0].clone());
            continue;
        }
        let new_solution1 = join_solutions(&pair[0].path, &pair[1].path);
        let new_solution2 = join_solutions(&pair[1].path, &pair[0].path);

        crossed_pop.push(Solution::new(matrix, new_solution1)?);
        crossed_pop.push(Solution::new(matrix, new_solution2)?);
    }

    Ok(crossed_pop)
}

fn mutating(matrix: &AdjencyMatrix, population: &mut Vec<Solution>, mutate_ratio: f32) -> io::Result<()> {
    let mut rng = rand::rng();

    for solution in population {
        let random_num : f32 = rng.random();
        if random_num >= mutate_ratio { continue; }

        mutate_path(&mut solution.path);
        let new_cost = calc_path_cost(matrix, &solution.path, true)?;
        solution.cost = new_cost;
    }

    Ok(())
}

pub fn find_shortest_path(matrix: &AdjencyMatrix, population_size: u32, tournament_size: usize, mutate_ratio: f32, max_iterations: u32) -> io::Result<Vec<usize>> {
    let mut population = create_initial_population(matrix, population_size)?;
    let mut best = population.iter().min_by_key(|a| a.cost ).unwrap().clone();

    for iter in 1..=max_iterations {
        population = tournament_selection(&population, tournament_size)?;
        population = crossing(matrix, &population)?;
        mutating(matrix, &mut population, mutate_ratio)?;

        let current_best = population.iter().min_by_key(|a| a.cost).unwrap();
        if current_best.cost < best.cost {
            best = current_best.clone();
        }

        println!("iter {:>4}/{} | overall best: {:>5} | current best {:>5}", iter, max_iterations, best.cost, current_best.cost);
    }

    return  Ok(best.path.clone())
}

