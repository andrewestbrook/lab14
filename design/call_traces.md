# Call traces

Each box is one call. The newest call is on top of the pile. A call waits until the call
above it answers, then the answers flow back down the pile (read the arrows from top to bottom).

## Task 1: `contains`

`contains(values, target)` asks: is `target` in the list?

- Base case: an empty list contains nothing, so answer `false`.
- If the first item is the target, answer `true`.
- Otherwise ask the same question about the rest of the list, `&values[1..]`, and pass its answer back.

### Trace 1: `contains(&[7, 12, 3], 3)` (found at the end)

```
                  (newest call, top of the pile)
  +--------------------------------------------------+
  | call 3: contains(&[3], 3)                        |
  |   list is not empty                              |
  |   first item 3 == 3 ? yes  -> found it           |
  |   returns true                                   |
  +--------------------------------------------------+
            | answers true
            v
  +--------------------------------------------------+
  | call 2: contains(&[12, 3], 3)                    |
  |   list is not empty                              |
  |   first item 12 == 3 ? no                        |
  |   asks contains(&[3], 3) and waits ...           |
  |   ... gets true, returns true                    |
  +--------------------------------------------------+
            | answers true
            v
  +--------------------------------------------------+
  | call 1: contains(&[7, 12, 3], 3)                 |
  |   list is not empty                              |
  |   first item 7 == 3 ? no                         |
  |   asks contains(&[12, 3], 3) and waits ...       |
  |   ... gets true, returns true                    |
  +--------------------------------------------------+
                  (first call, bottom of the pile)

  Final answer: true      Calls made: 3
```

### Trace 2: `contains(&[7, 12, 3], 5)` (not found)

```
                  (newest call, top of the pile)
  +--------------------------------------------------+
  | call 4: contains(&[], 5)                         |
  |   list is empty -> base case                     |
  |   returns false                                  |
  +--------------------------------------------------+
            | answers false
            v
  +--------------------------------------------------+
  | call 3: contains(&[3], 5)                        |
  |   first item 3 == 5 ? no                         |
  |   asks contains(&[], 5) and waits ...            |
  |   ... gets false, returns false                  |
  +--------------------------------------------------+
            | answers false
            v
  +--------------------------------------------------+
  | call 2: contains(&[12, 3], 5)                    |
  |   first item 12 == 5 ? no                        |
  |   asks contains(&[3], 5) and waits ...           |
  |   ... gets false, returns false                  |
  +--------------------------------------------------+
            | answers false
            v
  +--------------------------------------------------+
  | call 1: contains(&[7, 12, 3], 5)                 |
  |   first item 7 == 5 ? no                         |
  |   asks contains(&[12, 3], 5) and waits ...       |
  |   ... gets false, returns false                  |
  +--------------------------------------------------+
                  (first call, bottom of the pile)

  Final answer: false     Calls made: 4
```

When the target is missing, the pile always grows one call taller than the list is long,
because the last call is the one that receives the empty list.
