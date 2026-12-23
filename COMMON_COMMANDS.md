# All tests in one bin
cargo test --bin 09

# Tests whose name contains a word (it's a substring match)
cargo test --bin 09 corner

# Exactly one test, using its full path
cargo test --bin 09 tests::some_corner_stuff -- --exact

# Several bins at once
cargo test --bin 08 --bin 09

# Several tests in one bin: give the names after --
cargo test --bin 09 -- some_corner_stuff other_test

# Everything (all bins plus the lib)
cargo test

# List the tests without running them
cargo test --bin 09 -- --list


cargo test --bin 09 corner -- --nocapture
