// mimi is a nice cat
// github : https://github.com/MohssineX
// Copyright (C) 2026 Mohssine <https://github.com/MohssineX>
// SPDX-License-Identifier: BSD-3-Clause

// clear

const CLEAR_SCREEN_SEQ: &str = "\x1b[H\x1b[2J\x1b[3J";

fn clear_screen() {
    print!("{}", CLEAR_SCREEN_SEQ);
}

fn main() {
    clear_screen();
    std::process::exit(0);
}
