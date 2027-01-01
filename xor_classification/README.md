# 🧠 XOR: learning a little more every time

[Getting Started](../getting_started/README.md) learns XOR and forgets it. This example learns the
same four rows the way larger problems are learned: the data is in a file, and what was learned is
kept, so that the next run carries on where the last one stopped.

XOR ("exclusive or") is 1 when exactly one of its two inputs is 1:

| `a` | `b` | answer |
| --- | --- | ------ |
| 0   | 0   | 0      |
| 0   | 1   | 1      |
| 1   | 0   | 1      |
| 1   | 1   | 0      |

It is the classic first test of a method that grows networks, because no straight line separates the
1s from the 0s.

## What happens

1. **Write the data.** The four rows go to a file, in the
   [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
2. **Start from the champion of the last run.** The first time there is none. NEAT-AI then makes a
   network that suits the data, with random weights. The data has answers from 0 to 1, so the output
   neuron is one that answers from 0 to 1 too.
3. **Evolve** until the error is at most a tenth of what it was, or until 2,000 generations or five
   minutes have passed. The first run stops at a mean squared error of 0.05 or less.
4. **Save** the champion, and draw two pictures.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example xor_classification
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes from less than a second to half a minute. Run it again, and it goes on from there. To start
all over, remove the folder `.xor-classification`.

## What you will see

This is the fifth run:

```text
🧠 XOR: learning a little more every time

Run 1:    7 generations, error 0.00877900
Run 2:   13 generations, error 0.00059466
Run 3:   84 generations, error 0.00004921
Run 4:  818 generations, error 0.00000389
Run 5:   16 generations, error 0.00000025

The champion has 15 neurons and 33 synapses. It answers:
  0 XOR 0 = 0   it says -0.001
  0 XOR 1 = 1   it says 1.000
  1 XOR 0 = 1   it says 1.000
  1 XOR 1 = 0   it says 0.001

The champion and the pictures are in .xor-classification.
There is nothing left to learn. Remove that folder to start again.
```

Read it like this:

- After the first run all four answers are on the right side of 0.5. The later runs only bring them
  closer to 0 and 1.
- How long a run takes is luck. The fourth one needed 818 generations for what the fifth one did
  in 16.
- An answer can be a little below 0 or above 1. Evolution may change the function of the output
  neuron, and did so here.
- With an error of 0.000001 or less there is nothing left to learn, and another run only draws the
  pictures again.

On the same computer the runs are always the same. Another kind of processor rounds some numbers
differently, and can take evolution another way.

### How the error fell

`progress.svg` has one point for the first network and one for each run:

![The error falls from 0.19 to below 0.000001 in five runs](../docs/screenshots/xor_classification/progress.svg)

### What the network answers in between

Nobody asked the network about 0.3 and 0.8, but it has an answer. `boundary.svg` shows the answers
to all inputs from 0 to 1. Blue is 0, red is 1, and white is in between. The circles are the four
rows, in the colour of the right answer.

![XOR decision boundary](../docs/screenshots/xor_decision_boundary.svg)

Only the four corners were learned. What is between them is the champion's own guess, and another
champion guesses otherwise.

## The files

Everything is in `.xor-classification`, which git ignores:

- `data/xor.bin`: the four rows.
- `champion.json`: the network, and where the next run starts.
- `progress.csv`: the generations so far and the error, one line for each run.
- `progress.svg` and `boundary.svg`: the pictures.

## Things to try

These are in [`xor_classification.rs`](xor_classification.rs):

- Change the answers to those of AND (only 1 and 1 give 1). Remove the folder first: the champion
  for XOR is a poor start for it.
- Set `costOfGrowth` to 0.0001, so that a neuron or a synapse has to be worth its cost. The champion
  stays smaller. How close do its answers get?
- Set `trainPerGen` to 5. Five networks in every generation then also learn with backpropagation.
  Are the later runs shorter?
