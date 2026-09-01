use crate::utils::print_vec_as_cycle;

mod tsp_lib;
mod adjency_matrix;
mod simulated_annealing;
mod genetic_algorithm;
mod utils;


fn main() {
    // let path = "src\\br17.atsp";
    let path = "src\\ftv170.atsp"; //ftv170: 2755

    let matrix = tsp_lib::read_tsplib_file(&path)
        .expect("Could not read the file");
    // matrix.print();

    let result = simulated_annealing::find_shortest_path(&matrix, 5000.0, 0.9999, 1e-20); // ~5k
    // let result = genetic_algorithm::find_shortest_path(&matrix, 1000, 25, 0.2, 3000); //~7k-8k

    match result {
        Ok(r) => print_vec_as_cycle(&matrix, &r),
        Err(e) => print!("{}",e)
    };
}
