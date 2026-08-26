mod tsp_lib;
mod adjency_matrix;
mod simulated_annealing;
mod utils;


fn main() {
    // let path = "src\\br17.atsp";
    let path = "src\\ftv170.atsp"; //ftv170: 2755
    let matrix = tsp_lib::read_tsplib_file(&path)
        .expect("Could not read the file");

    matrix.print();

    let _ = simulated_annealing::find_shortest_path(&matrix, 5000.0, 0.9999, 1e-20);
}
