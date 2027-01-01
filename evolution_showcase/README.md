# 🌱 Evolution Showcase: a long run, from a first network that suits the data

Most of the examples start evolution from a network with no hidden neurons, and stop after a few
hundred generations. This one starts better and runs for thousands. It shows two things:

- NEAT-AI can look at your data and make a **first network that suits it**.
- How a population gets better and its networks grow over a **long run**.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** A network made by hand, the _teacher_, answers 96 random questions. It has
   four inputs, four hidden neurons that each compare two of the inputs, and one output. Evolution
   sees the questions and the answers, never the teacher.
2. **Make a first network for that data.** `Creature::for_dataset` looks at the records, and at the
   **cost**, which is how errors are measured. It decides:
   - how many hidden neurons to start with. Here that is four, from the number of inputs and
     outputs;
   - which squashes suit them. The output becomes a plain sum (`IDENTITY`), because the answers can
     be any number, and it starts at the average answer;
   - how large the random weights should be, so that no neuron starts out stuck.

   The weights are still random, so the first network knows nothing yet.
3. **Evolve.** `evolve` breeds 12 networks in every generation. It runs until the mean squared error
   is at most 0.05, or until five minutes have passed. A run tells what happens in it, and the
   example prints a line after 1, 10, 100 and 1,000 generations.
4. **Save** the champion and a chart of the run.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example evolution_showcase
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes about half a minute.

## What you will see

```text
🧬 Evolution showcase: this takes up to 5 minutes

Generation  Best score  Mean neurons  Mean synapses
         1     -2.9399           8.7           18.9
        10     -1.1551           9.0           20.6
       100      0.3759          10.3           32.4
      1000      0.8672          24.1          172.5

Generations:  2420
Error:        0.0499
At the start: 9 neurons, 20 synapses
The champion: 31 neurons, 355 synapses

The teacher, the champion and a chart are in
.evolution-showcase.
```

Read it like this:

- The score is 1 minus the error. In the first generation the error of the best network is 3.9. That
  is little better than giving the average answer to every question, which has an error of 5.1.
- Ten times as many generations each time, and the gain gets smaller. The first improvements are
  easy to find, the last ones are not.
- The networks hardly grow in the first hundred generations. They get better by changing their
  weights. After that they need more neurons and synapses to go on.
- The champion is far larger than the teacher, which has 9 neurons and 12 synapses. Evolution found
  another way to the same answers, and with `costOfGrowth` at 0 nothing holds its size back.

On the same computer every run gives the same networks. Another kind of processor rounds some
numbers differently, and can take evolution another way.

The run is summed up in a chart, `.evolution-showcase/evolution_summary.svg`. This is the one from
the run above:

![What evolution started with and what it came to](../docs/screenshots/evolution_showcase/evolution_summary.svg)

## The files

Everything is in `.evolution-showcase`, which git ignores:

- `data/training.bin`: the questions and answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
- `teacher.json`: the network that made them.
- `champion.json`: the network that evolution found.
- `evolution_summary.svg`: the chart.

## Things to try

- Start with no hidden neurons: put `Creature::new(4, 1, &mut || numbers.next())?` in
  `first_network`, in [`evolution_showcase.rs`](evolution_showcase.rs). How far does it get in the
  same time?
- Change `seed` in `OPTIONS`. Luck matters in evolution: with most other seeds the error is between
  0.05 and 0.15 after two minutes, and with some it stays there.
- Raise `populationSize` to 100. Every generation takes longer, and gets further. Is it worth it?
- Raise `costOfGrowth` to 0.0001, so that every synapse costs a little. The champion stays smaller.
  What does that do to its error?
- After this, run [Ockham Pruning](../ockham_pruning/README.md), which makes a finished network
  smaller without making it worse.
