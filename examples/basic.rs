use eisenstein_bench::{DEFAULT_ROTATIONS, E12};

fn main() {
    let start = E12::new(5, 0);
    let rotor = E12::new(2, 1);
    println!("start={start:?} rotor={rotor:?} default rotations={DEFAULT_ROTATIONS}");
    println!("Run `eisenstein-bench full` for the drift/disk/snap/norm table.");
}
