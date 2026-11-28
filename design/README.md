# Design artifacts

1. `call_traces.md`: a hand-drawn call trace for `contains(&[7, 12, 3], 3)` and for
   `all_distinct(&[4, 9, 4])`. One box per call, showing the list it received and what it returns.
2. Revised flowcharts for each changed function: `exits`, `is_exit`, `print_warnings`,
   `place_hazards`, `bat_destination`, `wake_wumpus`, and `play` (as images or PDFs).
3. An updated structure chart for the whole project, including all modules.

## Files

Every flowchart is saved twice: a `.drawio` file (open it in draw.io) and a `.png` image.

| File | What it shows |
| --- | --- |
| `call_traces.md` | Call traces for `contains` (Task 1) and `all_distinct` (Task 6) |
| `contains` | Recursive `contains`: base case, then the call on the rest as a predefined process |
| `all_distinct` | Recursive `all_distinct`: base case, the `contains` question, then the call on the rest |
| `exits` | Table lookup `CAVE[(room - 1) as usize]` |
| `is_exit` | `contains(&exits(room), target)` |
| `print_warnings` | Loop over the exits with one flag per warning |
| `place_hazards` | Pick six rooms, check them with `all_distinct`, repeat if needed |
| `bat_destination` | Random room from 1 to `ROOM_COUNT` |
| `wake_wumpus` | 3 in 4 chance to move to a random exit from the table |
| `read_exit` | Ask for a room from 1 to `ROOM_COUNT` until it is an exit |
| `play` | The whole game loop with two pits, two bat rooms, and `ARROWS` arrows |
| `structure_chart` | The whole project: `main`, the six games, `input`, and the Wumpus functions |
