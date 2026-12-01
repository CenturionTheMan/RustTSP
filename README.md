# Introduction

The RustTSP project is a console application designed to
solve the Asymmetric Travelling Salesman Problem (ATSP),
searching for the shortest cycle that visits every city exactly once
and returns to the starting point.

The project was created primarily as a way to **learn the Rust programming language**.
The Travelling Salesman Problem was chosen as a well-known and easily verifiable task
that covers many core aspects of the language, such as:

- ownership and borrowing
- structs and `impl` blocks
- modules
- error handling with `Result`
- iterators and closures
- generics
- external crates ([rand](https://crates.io/crates/rand))

The application reads problem instances in the
[TSPLIB](http://comopt.ifi.uni-heidelberg.de/software/TSPLIB95/) format
and solves them using one of two metaheuristic algorithms:

- Simulated Annealing
- Genetic Algorithm

# Project structure

```
RustTSP/
├── LICENSE
├── README.md
└── tsp_rust/
    ├── Cargo.toml
    └── src/
        ├── main.rs                 # Entry point: choose instance and algorithm
        ├── tsp_lib.rs              # Reads TSPLIB (.atsp) files
        ├── adjency_matrix.rs       # Adjacency matrix storing distances between cities
        ├── simulated_annealing.rs  # Simulated annealing solver
        ├── genetic_algorithm.rs    # Genetic algorithm solver
        ├── utils.rs                # Path cost, mutation, random paths, printing
        ├── br17.atsp               # 17-city instance
        └── ftv170.atsp             # 171-city instance
```

# User guide

### Requirements

To build and run the application, the user needs a Rust toolchain
supporting edition 2024 (Rust 1.85 or newer).
All dependencies are downloaded automatically by Cargo.

### Running the application

The application can be launched with the following commands:

```bash
git clone https://github.com/CenturionTheMan/RustTSP.git
cd RustTSP/tsp_rust
cargo run --release
```

Building in release mode is recommended, as both algorithms
perform hundreds of thousands of iterations.

### Configuration

The problem instance, the algorithm and its parameters are selected in the `src/main.rs` file.
To switch algorithms, the user comments out one call and uncomments the other:

```rust
let path = "src/ftv170.atsp";
let matrix = tsp_lib::read_tsplib_file(&path).expect("Could not read the file");

// Simulated annealing: (matrix, initial_temp, alpha, min_temp)
let result = simulated_annealing::find_shortest_path(&matrix, 5000.0, 0.9999, 1e-20);

// Genetic algorithm: (matrix, population_size, tournament_size, mutation_ratio, max_iterations)
// let result = genetic_algorithm::find_shortest_path(&matrix, 1000, 25, 0.2, 3000);
```

Two sample instances are included in the project:

- `br17.atsp` - 17 cities
- `ftv170.atsp` - 171 cities

### Output

During execution, the application prints the progress of the search in every iteration.
Once finished, it displays the best route found together with its total cost:

```
[COST]: 5012
42 -> 17 -> 3 -> ... -> 88 -> 42
```

# Algorithms

### Simulated Annealing

The algorithm starts from a random route and repeatedly creates a neighbouring
solution by swapping two random cities. A better solution is always accepted,
while a worse one is accepted with a probability that decreases as the
temperature drops. This allows the search to escape local minima in its early stages.

### Genetic Algorithm

The algorithm maintains a population of routes that evolves over many generations.
In each generation the application performs:

- tournament selection
- crossover, which combines two parent routes while keeping every child a valid route
- mutation, which swaps two random cities

# License

The project is licensed under the Apache License 2.0. See [LICENSE](LICENSE) for details.
