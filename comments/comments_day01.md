# Implementation
## What it does
- Reads each line on the input, writes to a HashMap and counts;
- Converts the HashMap into a Vector of (key, value);
- Sorts using the value, first ascending, then descending.

## What I miss
- If I had more free time I'd probably aim for a solution that would evaluate the 3 max/min values on the first read, avoiding the sort altogether. Probably something like tracking the top/bottom 3 and checking, something like (Python):

```python
m0, m1, m2 = 0, 0, 0  # m0 = top1, m2 = top3

num = input()
count = counts.get(num)

if num > m0:
    m0, m1, m2 = num, m0, m1
elif num > m1:
    m1, m2 = num, m1
elif num > m2:
    m2 = num
```

# Rust
- Googling docs and snippets instead of relying on LLMs is refreshing;