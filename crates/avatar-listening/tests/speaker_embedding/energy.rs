pub(super) fn energy(log_energy: f64) -> f64 {
    log_energy.exp()
}

pub(super) fn energies_close(actual: f64, expected: f64, relative: f64, absolute: f64) -> bool {
    (energy(actual) - energy(expected)).abs() <= relative * energy(expected) + absolute
}
