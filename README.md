# 🎓 Weighted average calculator

A simple, robust CLI application written in Rust to calculate the weighted average of your university exams.

This tool is specifically tailored to the **Italian university grading system**:

- Grades must be between **18** and **30** (Note: *30L* or *30 e Lode* is calculated as a standard 30).

- Credits (CFU) must be between **1** and **30**.

## 🚀 How to use

1. **Start the application** using Cargo:

    ```bash
    cargo run
    ```

2. **Insert an exam**: Type the grade and the credits for a single exam, separated by a space (for example, `28 9`), then press Enter.

3. **Repeat**: Add as many exams as you need, one per line.

4. **Get your average**: When you are done inserting your exams, type `q` and press Enter to calculate and display your final weighted average.

## 🛠️ Example usage

```plaintext
Welcome to the Weighted Average Calculator!
Please enter each exam's grade and credits separated by a space (e.g., '28 9').
Type 'q' and press Enter when you're done to see your final average.
> 28 9
> 30 12
> 25 6
> q
Your weighted average is: 28.222
```
