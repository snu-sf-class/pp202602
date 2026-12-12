# Principles of Programming Final - Problem 4

Read `src/shared.rs` and follow the instructions in its comments.

`original/shared.rs` is a copy of the given `src/shared.rs`. Use it to check what the original code was.

**WARNING: Read the restrictions below carefully.**

If you break any of these rules, **you will get zero points for this problem.**

- Only your `src/shared.rs` file is graded. You may change other files, such as by adding your own tests, but those changes won't be considered in grading.
- Use only safe Rust. Don't write `unsafe`.

Timeout: 30 sec.

## Link

- [Coder](https://sfexam.snu.ac.kr:9095)
- [GitLab](https://sfexam.snu.ac.kr:9093)

## Opening each project

**IMPORTANT: The editor won't show compiler errors correctly unless you open the right project folder.**

1. Go to the Coder link above.
2. Launch `code-server`.
   - If the window shows only a white screen, use the link in the repo's `ACCESS_CODER.md` instead.
3. Open `File > Open Folder`, either from the menu bar or by pressing `Ctrl+Shift+P` (`Cmd+Shift+P` on Mac) and searching for "Open Folder".
4. Select the folder for the problem you're solving (for example, `pp-final-1`).
5. Check that `rust-analyzer` appears in the bottom-left status bar with no error.


## Testing your code

### Using the editor

If the project is loaded correctly, you can open `src/test.rs` and run tests by clicking `Run Test` above each `#[test]`.

### Using a terminal

1. Open a terminal in the editor from `View > Terminal`, or press `Ctrl+Shift+P` (`Cmd+Shift+P` on Mac) and search for "Toggle Terminal".
2. Check that the terminal prompt shows your project folder (for example, `pp-final-1`). If it doesn't, run `cd ~/pp-final-1`.
3. Run `cargo test`.

You can also run `src/main.rs` with `cargo run`.


## Formatting and linting your code

To format your code automatically, run `cargo fmt`.

To analyze your code and get suggestions for fixes, run `cargo clippy`.


## Submitting your code

1. Copy the contents of `src/shared.rs` from Coder.
2. Open the GitLab web editor using the link in the repo's `ACCESS_CODE_EDIT.md`.
3. Replace the code in the editor with your solution and click "Commit changes".
   - Commit to the `main` branch.
4. You're graded on the last commit in the `main` branch. Before you finish the exam, make sure all your changes are committed.
