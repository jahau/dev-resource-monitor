# Sampling overhead

A sample reads the CPU and memory use of the computer and all processes and groups them. Its cost grows with the number of
processes.

| Computer | Processes | Median | Longest | At one sample every 2 s |
|---|---|---|---|---|
| 4 logical CPUs, Ubuntu, in normal use | 188 | 33 ms | 44 ms | 1.7 % of one logical CPU, 0.4 % of the computer |
| GitHub runner, 4 logical CPUs, Windows | 145 | 8 ms | 13 ms | 0.5 % of one logical CPU, 0.1 % of the computer |
| GitHub runner, 4 logical CPUs, Ubuntu | 37 | 5 ms | 6 ms | 0.3 % of one logical CPU, 0.1 % of the computer |

Measure your own computer with this command, which takes 15 samples in about half a minute:

```console
cargo run --release --example overhead
```

The application also shows how long the latest sample took at the top of its window.

- **The first sample of a process costs more,** because its program, working directory and project are looked up once.
- **Finding the GPU** can take more than a second. It happens once, at the third sample.
- **Drawing is not included.** The window is a web view, which has its own processes and memory. They are normally
  listed under "Other processes".
- **History** holds one hour of samples and 24 hours of averages per minute. With 10 workloads that is about a megabyte at the
  default interval.

A longer interval in the settings lowers the cost in proportion, and short peaks become less visible.
