use super::*;

/// Every value is counted in one bin, also NaN and infinite ones: no index out of range, and the bins sum up to the total.
#[kani::proof]
#[kani::unwind(6)]
fn add_counts_every_value_in_a_bin() {
    let num_bins: usize = kani::any();
    // more bins only make the table longer
    kani::assume(num_bins <= 4);
    let mut histogram = Histogram::new(num_bins);
    histogram.add(kani::any());
    histogram.add(kani::any());
    assert_eq!(histogram.bins().len(), num_bins.max(1));
    assert_eq!(histogram.total(), 2);
    assert_eq!(histogram.bins().iter().sum::<usize>(), 2);
}
