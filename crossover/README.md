# 🔀 Crossover: a child that is better than both of its parents

NEAT-AI makes new networks in two ways. **Mutation** changes one network a little. **Crossover**
takes two networks, a mother and a father, and makes a child with some neurons of each. This example
shows what that is good for, and when it can't work.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** A network made by hand, the _teacher_, answers 500 random questions. It has
   three inputs, three hidden neurons and one output.
2. **Breed two relatives.** Each parent is a copy of the teacher that was spoilt in two of its four
   neurons. The mother's first two hidden neurons are right, and the father's third one and his
   output. So both give poor answers.

   A child gets every neuron from one parent or the other, with all the synapses that lead into it.
   About one child in 16 gets the four that are right, and is as good as the teacher.
3. **Breed with a stranger.** The father is the same, but his hidden neurons have other names, as
   they do when two networks grow up apart. NEAT-AI pairs neurons **by name**, so it finds nothing
   here to choose between: a child would be a copy of one of its parents, and isn't born.

   `aligned_to` compares the two networks and gives the father's neurons the names of the mother's
   that have the same connections. After that the two breed like relatives.
4. **Evolve** a network for the same data, from random weights. In every generation NEAT-AI chooses
   parents, the better ones more often, breeds them, and mutates the children. It stops when the
   mean squared error is at most 0.02, or after five minutes.
5. **Save** the networks and a chart of the run.

```mermaid
flowchart LR
    M["👩 Mother<br/>hidden 0 ✅ hidden 1 ✅<br/>hidden 2 ❌ output ❌"]
    F["👨 Father<br/>hidden 0 ❌ hidden 1 ❌<br/>hidden 2 ✅ output ✅"]
    C["🐣 Best child<br/>hidden 0 ✅ hidden 1 ✅<br/>hidden 2 ✅ output ✅"]
    M --> C
    F --> C
```

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example crossover
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
🔀 Crossover: a child that is better than both of its parents

Errors (0 is perfect)
  The mother:                       0.2204
  The father:                       0.3850
  Their best child:                 0.0000
  123 of their 172 children are better than both parents.

The same father, but his hidden neurons have other names
  Children:                         0
  The best child with names matched: 0.0000

Evolving a network from random weights...
  Generations:  46
  Error:        0.0199

The networks and a chart are in .crossover.
```

Read it like this:

- The pair tried 200 times and had 172 children. The other 28 would have been copies of a parent.
- No mutation was needed for a perfect child. Everything it needed was already there, in two
  networks that were each no good.
- Parents this well matched are rare in a real run. There, breeding mixes what has been found so
  far, and mutation finds what is new.
- In a real run NEAT-AI lines up the names itself before it breeds. For parents that have little in
  common it can also put a part of one into the other, or plant new neurons between them. The
  options `geneticCompatibilityThreshold` and `interSpeciesCrossoverThreshold` say when.

On the same computer every run gives the same networks. Another kind of processor rounds some
numbers differently, and can take evolution another way.

The run is summed up in a chart, `.crossover/evolution_summary.svg`. This is the one from the run
above:

![What evolution started with and what it came to](../docs/screenshots/crossover/evolution_summary.svg)

## The files

Everything is in `.crossover`, which git ignores:

- `data/training.bin`: the questions and answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
- `teacher.json`, `mother.json`, `father.json` and `child.json`: the networks of steps 1 and 2.
  Compare the child's neurons with its parents'.
- `champion.json`: the network that evolution found.
- `evolution_summary.svg`: the chart.

## Things to try

All of these are in [`crossover.rs`](crossover.rs):

- Give both parents the same neuron wrong: change one `true` of the mother to `false`. Breeding
  can't bring back what neither parent has, so how good is the best child now?
- Lower `BIRTHS` to 10. Is a perfect child still among them?
- Change `seed` in `OPTIONS`. With seeds 1 to 8 it took between 26 and 194 generations.
- Lower `targetError` to 0.001. Where does evolution get in five minutes?
- After this, run [Evolution Showcase](../evolution_showcase/README.md), which follows a population
  through a longer run.
