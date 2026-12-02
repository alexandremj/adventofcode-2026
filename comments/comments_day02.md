# Implementation

## What it does

### Part 01

- Iterates over characters on the input command line, calculating the distance between the current checkpoint and the next checkpoint.
- For the calculation we implemented the mapping as a series of six functions using match statements. Another option would be using a matrix, but I thought the functions would be easier to read and change later if needed.
- The idea is that since the order of the checkpoints is constant, so is the distance between c1 and c2.

### Part 02

- The reordering is somewhat weird, but we can abstract the ordering issue if we notice that (given constant distances) we will always have `max_distance` operations (moving from c1 to c1) until we consume all of `c1`, in which case `max_distance-1` is used to travel to `c2`. Thus, the optimal distance is:

```python
distance = (
    (n_c1 - 1) * max_distance # c1 starts the evaluation, so we don't have a (max_distance-1) trip first
    + max_distance - 1 + (n_c2 - 1) * max_distance
    ...
    + max_distance - 1 + (n_cn - 1) * max_distance
)
```

I just added a small guard since the input doesn't have any `y`s (leading to the `n_cn-1` being negative), but for the small input we got it wasn't needed.

## Rust

- I probably never would have noticed that the input doesn't have any `y`s if I didn't get Rust's warning regarding an overflow.
-
