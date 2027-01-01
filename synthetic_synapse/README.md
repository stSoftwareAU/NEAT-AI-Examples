# 🧬 Synthetic Synapses: let training try the connections that a network lacks

NEAT-AI improves a network in two ways. Evolution changes its structure: it adds and removes neurons
and synapses. Training only changes the weights of the synapses that are there. So training can
never find out that a synapse is missing, and evolution may take long to try the right one.

NEAT-AI's trainer can help with that. Before it starts, it adds every synapse that is missing
between two neighbouring layers, with weight 0. A synapse like that is called _synthetic_. It
changes no answer, because whatever it carries is multiplied by 0. But the trainer now sees what
would happen if its weight were a little more or a little less, and changes it if that helps.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** A network with random weights, the teacher, answers 256 random questions, each
   with five numbers from -1 to 1. Another 1,000 questions are kept apart, to check the result with.
2. **Make ten sparse networks** to learn the same answers. Each has twelve hidden neurons. Every one
   of those listens to only two of the five inputs, and speaks to only one of the two outputs. That
   makes 36 synapses. With all that fit between the layers it would have 84, so 48 are missing.
3. **Train** each network twice, for twenty rounds. In the first training, NEAT-AI has only the 36
   synapses. In the second one, it also tries the missing ones in every round. Everything else is
   the same.
4. **Save** the trained networks, and a chart.

There is no evolution here, so you see what the trainer does by itself.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example synthetic_synapse
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes about half a minute.

## What you will see

```text
🧬 Synthetic synapses: let training try the connections that a network lacks

Errors on 1,000 new questions, and how many synapses the network has then:

  network  untrained        only its own     also the missing
        1  0.2781, 36       0.0013, 36       0.0006, 84
        2  0.2218, 36       0.0598, 36       0.0004, 84
        3  0.1975, 36       0.1316, 36       0.0496, 84
        4  0.1847, 36       0.0010, 36       0.0004, 84
        5  0.2709, 36       0.0013, 36       0.0004, 84
        6  0.2623, 36       0.0593, 36       0.0007, 84
        7  0.2275, 36       0.0498, 36       0.0080, 84
        8  0.2133, 36       0.0012, 36       0.0005, 84
        9  0.1537, 36       0.0292, 36       0.0010, 63
       10  0.1849, 36       0.0731, 36       0.0091, 84

The average of the ten:
  only its own synapses: 0.0408
  also the missing ones: 0.0071

The networks and the chart are in .synthetic-synapse.
```

Read it like this:

- In each column, the first number is the mean squared error on the 1,000 new questions, and the
  second is how many synapses the network has.
- All ten networks learn more when the missing synapses are tried. On average, the error that is
  left is about six times smaller.
- Some networks, such as 1 and 4, do well with their own 36 synapses already. Others, such as 2 and
  10, are still far from it after all twenty rounds.
- Every run gives the same numbers, because all the random numbers come from a seed.

The chart shows the average error of the ten networks after each round:

![Two lines of the error as training goes on: the one that also tries the missing synapses falls lower](../docs/screenshots/synthetic_synapse.svg)

## It costs synapses

NEAT-AI takes a synthetic synapse out again after the training, but only if its weight is still 0.
And the trainer usually changes all the weights at least a little. So nine of the ten networks end
up with all 84 synapses.

Network 9 is different. In about one round of four, NEAT-AI's trainer works in another way, and then
it often changes only some of the weights, which it draws at random. The other synthetic synapses
stay at 0, and go again. For network 9, only such rounds made the error smaller.

So this is a good way to find out what a sparse network lacks, but the network does not stay sparse.
In a real project, take out what it doesn't need afterwards:
[✂️ Ockham Pruning](../ockham_pruning/README.md) removes synapses as long as that makes the score
better.

Why not begin with every synapse, then? For a new network you can. With these ten, it works about as
well. But when you have a network that evolved for hours and answers well, you want to keep what it
has learned. Synthetic synapses add to it without changing a single answer first.

## In your own program

The program calls `neat_ai::training::run::train_and_finish`. One field decides whether it tries the
missing synapses:

```rust
let how = Finish {
    try_connections: true,
    plank_constant: 1e-7, // a weight closer to 0 than this counts as 0
    feedback_loop: false,
};
```

In the TypeScript package, the same is the option `syntheticSynapses: true` of `train`. Evolution
trains some of its networks too, but it never tries missing synapses in those trainings. It finds
new synapses with its mutations, and with [Discovery](../discovery/README.md).

At most 50 synapses are tried for each neuron, so that a large network doesn't grow without limit.

## The files

Everything is in `.synthetic-synapse`, which git ignores:

- `own-1.json` to `own-10.json`: the networks that were trained with their own synapses.
- `also-1.json` to `also-10.json`: the same networks, trained with the missing ones too.
- `training.svg`: the chart.
- `data/training.bin`: the 256 questions and their answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
- `new/records.bin`: the other 1,000.

## Things to try

These are in [`synthetic_synapse.rs`](synthetic_synapse.rs):

- Change `try_missing` to `try_missing && round == 0` in `train`, so that the missing synapses are
  tried only once. What happens to network 9?
- In `common/trainer.rs`, replace `trainer: None` with `trainer: Some("ordinary")`. Then every round
  changes all the weights. Do the networks still learn as much?
- Let each hidden neuron of `sparse_network` listen to one input instead of two. How much can the
  networks learn now with their own synapses?
