# A two-person editorial team

Put [noxlet.yaml](noxlet.yaml) in an empty directory and run the following there with `noxlet` on your `PATH`. The example uses fictional event details. No project tools are needed. Both members use fresh sessions.

```sh
noxlet init
noxlet team
noxlet thread "Bulletin"
noxlet send --thread th1 "Book swap on 17 May, 14:00–16:00, Willow Library, Room B. Entry is free. No registration required. Each visitor may bring up to three books. Unused books are returned to their owners. No information about parking or refreshments."
noxlet task --thread th1 "Draft the book swap notice using every confirmed fact. Invent a welcoming heading of 3 to 5 words. Exactly two lines: heading, then a 35 to 55 word body. Omit unconfirmed topics."
noxlet task --to editor --thread th1 --after t1 "Polish the draft for clarity. Keep all confirmed facts and the heading. Exactly two lines: heading, then a 35 to 55 word body. Omit unconfirmed topics."
noxlet task list
```

These IDs assume a new queue. The thread post supplies the facts without waking either member. The writer gets `t1` by default. `--after t1` holds `t2` until the draft succeeds and supplies the draft to the editor. Both tasks use the same thread, but the editor does not need the writer's model session.

To run the assignments, configure the [worker route](../../docs/cli.md#worker-route) for this directory and run `noxlet start`. Use `noxlet task show t1` and `noxlet task show t2` to check progress. If `t1` fails, inspect `noxlet report` before [recovery](../../docs/cli.md#retry-and-reconciliation). Once both are done, run `noxlet stop`. Check the final text against the brief before sharing it.

## Example result

> **Join Our Book Swap**
>
> Visit Willow Library, Room B, on 17 May from 14:00 to 16:00 for a free book swap. No registration is required. Each visitor may bring up to three books. Any books that aren’t swapped will be returned to their owners.
