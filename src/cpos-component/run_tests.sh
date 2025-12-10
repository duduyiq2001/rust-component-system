#!/bin/bash

# Array of test names
tests=(
    "test_merge_join"
    "test_strict_harmonic_strategy_simple_case"
    "test_strict_harmonic_strategy_three_components"
    "test_strict_harmonic_strategy_no_solution"
    "test_strict_harmonic_strategy_single_component"
    "test_strict_harmonic_strategy_invalid_request"
    "test_strict_harmonic_strategy_powers_of_two"
)

# Create output directory
mkdir -p test_outputs

echo "Running tests and saving outputs..."

# Run each test and save output
for test in "${tests[@]}"; do
    echo "Running $test..."
    cargo test -p component_core --lib "$test" -- --nocapture 2>&1 > "test_outputs/${test}.log"
    echo "  Saved to test_outputs/${test}.log"
done

echo ""
echo "All tests complete! Output files in test_outputs/"
echo ""
echo "Summary:"
for test in "${tests[@]}"; do
    if grep -q "test result: ok" "test_outputs/${test}.log"; then
        echo "  ✓ $test: PASSED"
    else
        echo "  ✗ $test: FAILED"
    fi
done
