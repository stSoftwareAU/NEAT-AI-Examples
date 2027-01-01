# ✂️ Neuron Pruning: take a neuron out, and let others stand in for it

An evolved network often has more neurons than it needs. Each one costs time at every answer. But
taking one out leaves a gap: the neurons that listened to it get a smaller or a larger sum than
before, and the answers go wrong.

This example shows how to fill that gap with what was measured while the network answered. It can
then lose far more neurons.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** A network made by hand, the teacher, answers 256 random questions, each with
   four numbers from -1 to 1. It has two hidden neurons, so that is all the task needs. Another
   1,000 questions are kept apart, to check the result with.
2. **Evolve** a network for the same data, that starts with sixteen hidden neurons. Nothing makes it
   smaller, because `costOfGrowth` is 0.
3. **Prune** the champion. Every time, the neuron goes that the network misses least, until no
   hidden neuron is left. This happens three times, with three ways to fill the gap. A network
   counts for as long as its mean squared error on the 256 questions is 0.01 or less.
4. **Save** the smallest network that still counts, and a chart.

## Three ways to fill the gap

Say that a hidden neuron answers 0.6 on average, and sometimes more or less, and that its synapse to
an output has a weight of 2.

- **Leave the gap.** The output now gets 1.2 too little on average.
- **Fill it with the average.** Add 2 × 0.6 = 1.2 to the bias of the output. On average the sum is
  right again. What is lost is only how the neuron went up and down. This is called a _bias fold_.
- **Average and a stand-in.** Find another neuron, or an input, that the output hears as well and
  that goes up and down in the most similar way. Change the weight of its synapse so that it speaks
  for the lost one too. What is lost is only what the two did not have in common.

A neuron that never changes is the best case: its average is all that it ever says, so the second
way loses nothing at all. And when two neurons always say the same, or the opposite, the third way
loses nothing either. The tests at the end of the program show both.

`prune_neuron`, a function of NEAT-AI's core, does the arithmetic for all neurons that listened to
the lost one. NEAT-AI's own [Discovery](../discovery/README.md) uses it too. You give it what you
measured:

```rust
let stats = PruneStats {
    mean_activation: 0.6,       // what it says on average
    variance: Some(0.04),       // how much it goes up and down
    proxy: Some(ProxyStats {    // the stand-in
        uuid: "hidden-7".into(),
        mean_activation: 0.4,
        variance: 0.05,
        covariance: 0.03,       // how much the two go up and down together
    }),
};
let smaller = prune_neuron(&network, "hidden-3", Some(&stats))?.creature;
```

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example neuron_pruning
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes about ten seconds.

## What you will see

```text
✂️ Neuron pruning: take a neuron out, and let others stand in for it

Evolving a network...
  The champion has 17 hidden neurons and 117 synapses.
  Error: 0.0049
  Error on 1,000 new questions: 0.0052

Pruning it, for as long as the error is 0.01 or less:
  leave the gap             17 hidden neurons become 16
  fill it with the average  17 hidden neurons become 11
  average and a stand-in    17 hidden neurons become 5

  The pruned network has 5 hidden neurons and 32 synapses.
  Error: 0.0092
  Error on 1,000 new questions: 0.0090

The networks and the chart are in .neuron-pruning.
```

Read it like this:

- All three start with the same champion. The better the gap is filled, the fewer neurons are left.
- The pruned network is about as good on questions that it has never seen as on the 256 that it was
  pruned with. So the measurements hold for more than those.
- Part of each run is luck, because NEAT-AI trains some of the networks as well and that never goes
  the same way twice. In seven runs, 13 to 16 hidden neurons were left when the gap stayed, 7 to 12
  with the average, and 2 to 6 with a stand-in. The order of the three was always the same.

The chart shows the error after each neuron that went:

![The error stays low the longest with a stand-in, then with the average, and rises first when the gap stays](../docs/screenshots/neuron_pruning.svg)

Taking a neuron out can even make the error a little smaller at first. Then what the neuron added
was more noise than help.

## Before you prune your own network

- **Measure with data like the real questions.** A neuron that never changed in your data may be the
  one that reacts to something rare. After pruning, the network no longer reacts to it, and nothing
  warns you.
- **Check with questions that you kept apart**, as this example does.
- [✂️ Ockham Pruning](../ockham_pruning/README.md) is another way to the same goal. It is a tool
  that is ready to use: it tries to remove synapses as well as neurons, and keeps what makes the
  score better. This example shows what is inside one such step.

## The files

Everything is in `.neuron-pruning`, which git ignores:

- `champion.json`: the network before pruning.
- `pruned.json`: the smallest network that still answers well.
- `pruning.svg`: the chart.
- `data/training.bin`: the 256 questions and their answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
- `new/records.bin`: the other 1,000.

## Things to try

These are in [`neuron_pruning.rs`](neuron_pruning.rs):

- Change `LIMIT` to 0.006, or to 0.05. How many neurons are left?
- Replace `LOGISTIC` in `learn` with `TANH`. Such a neuron answers from -1 to 1, and often about 0
  on average. What does the average still help?
- Set `costOfGrowth` to 0.0001, so that evolution itself keeps the network small. Is there still
  something to prune?
