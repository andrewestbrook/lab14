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

## Task 6: `all_distinct`

`all_distinct(values)` asks: is every item in the list different from the others?

- Base case: a list of zero or one items has no repeats, so answer `true`.
- Ask `contains(&values[1..], values[0])`: does the first item appear in the rest of the list?
  If yes, answer `false` right away.
- Otherwise ask the same question about the rest of the list, `&values[1..]`, and pass its answer back.

The counts below are calls to `all_distinct`. The `contains` question each box asks makes its
own small pile of calls (traced in Task 1); those are listed inside the box.

### Trace 3: `all_distinct(&[4, 9, 4])` (has a repeat)

```
                  (newest call, top of the pile)
  +----------------------------------------------------------+
  | call 1: all_distinct(&[4, 9, 4])                         |
  |   2 or more items, so not the base case                  |
  |   asks contains(&[9, 4], 4) -> true                      |
  |     (contains makes 2 calls: [9, 4] -> [4] finds 4)      |
  |   the first item 4 is repeated -> no need to go on       |
  |   returns false                                          |
  +----------------------------------------------------------+
                  (first call, bottom of the pile)

  Final answer: false     Calls to all_distinct: 1
  (plus 2 calls to contains)
```

The pile never grows past one box: the repeat is found by the very first `contains` question,
so `all_distinct` answers `false` without calling itself.

### Trace 4: `all_distinct(&[1, 2, 3])` (no repeat)

```
                  (newest call, top of the pile)
  +----------------------------------------------------------+
  | call 3: all_distinct(&[3])                               |
  |   one item -> base case, no question for contains        |
  |   returns true                                           |
  +----------------------------------------------------------+
            | answers true
            v
  +----------------------------------------------------------+
  | call 2: all_distinct(&[2, 3])                            |
  |   asks contains(&[3], 2) -> false                        |
  |     (contains makes 2 calls: [3] -> [] )                 |
  |   asks all_distinct(&[3]) and waits ...                  |
  |   ... gets true, returns true                            |
  +----------------------------------------------------------+
            | answers true
            v
  +----------------------------------------------------------+
  | call 1: all_distinct(&[1, 2, 3])                         |
  |   asks contains(&[2, 3], 1) -> false                     |
  |     (contains makes 3 calls: [2, 3] -> [3] -> [] )       |
  |   asks all_distinct(&[2, 3]) and waits ...               |
  |   ... gets true, returns true                            |
  +----------------------------------------------------------+
                  (first call, bottom of the pile)

  Final answer: true      Calls to all_distinct: 3
  (plus 5 calls to contains)
```

A list with no repeats always makes one `all_distinct` call per item, because the pile only
stops at the one-item list.
