# 🔬 Discovery at Scale: how large does a network have to be?

Here a large network answers questions, and NEAT-AI sees nothing but the questions and the answers.
It has to find a network of its own that gives the same answers. The large one is called the
_teacher_. This example does that with six teachers, the largest with 192 hidden neurons, and asks
two things: how large is the network that NEAT-AI finds, and how large can a teacher be?

NEAT-AI can change the structure of a network in two ways, and this example shows the first one:

- **At random.** Textbook NEAT adds a neuron or a synapse anywhere, and keeps it if the network got
  better. In a small network a good place is soon found. The larger the task, the more places there
  are, and the more tries are wasted.
- **Science-driven.** [NEAT-AI-Discovery](https://github.com/stSoftwareAU/NEAT-AI-Discovery) makes
  **structural mutation** **error-driven**. It looks at what each neuron does over all the data, and
  finds those that are **saturated** (always at their limit), **dead** (never active), **dormant**
  (hardly ever active), **bimodal** (only ever one of two values) or a **bottleneck** (everything
  has to pass through them). Then it works out which changes would make the error smaller. It needs
  a graphics card, so this example doesn't run it. [Discovery](../discovery/README.md) explains it.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the teachers.** They are random networks with 6, 12, 24, 48, 96 and 192 hidden neurons.
   All have six inputs and three outputs, and each neuron sends to about three of ten that come
   after it.
2. **Ask** each teacher 1,000 random questions of six numbers from -1 to 1, and write its answers as
   training data. Another 1,000 are kept apart, to check the result with.
3. **Evolve** a network for each teacher, until the mean squared error is 0.005 or for 500
   generations. That happens three times for each, from another first network every time.
   `Creature::for_dataset` makes those, with seven hidden neurons and random weights.
4. **Check** the champions with the 1,000 new questions.

Training is off here (`trainPerGen` is 0), so all that the networks learn comes from mutation and
breeding. It also means that every run gives the same numbers.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example discovery_at_scale
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes about two minutes, most of it for the two largest teachers.

## What you will see

```text
🔬 Discovery at scale: how large does a network have to be?

The teacher, and the champion that learned from its answers (mean of 3 runs):
  Neurons  Synapses    Average   Neurons  Synapses   Error   New   Generations
       15        22     0.0155        18        59  0.0048  0.0047      43
       21        61     0.0136        20        71  0.0049  0.0050      43
       33       155     0.0289        22        78  0.0050  0.0053     110
       57       491     0.0603        24        96  0.0050  0.0050     247
      105      1678     0.1211        31       142  0.0156  0.0164     500
      201      6134     0.1424        35       150  0.0314  0.0326     500

The networks and the chart are in .discovery-at-scale.
```

The first three columns are about the teacher, and the others about the champion:

- **Neurons** and **Synapses** are the size of a network. The six inputs and the three outputs count
  too.
- **Average** is the error of a network that gives the teacher's average answer to every question.
  Whoever does no better has learned nothing.
- **Error** is the champion's error on the questions that it learned from, and **New** is its error
  on the new ones. They are almost the same, so the champions did not just learn the answers by
  heart.
- **Generations** is how long it took.

Two things stand out.

**The champions stay small.** The fourth teacher has 57 neurons and 491 synapses. Its champions give
nearly the same answers with 24 neurons and 96 synapses. Only six numbers go into a teacher, and
however large it is, its answers change smoothly with them. So most of its neurons can be done
without.

**A larger teacher takes longer.** With up to 48 hidden neurons all the runs reach the target, in
more and more generations. With 96 and 192 none of them does within 500. They have learned a lot by
then: their errors are about an eighth and a quarter of those in the **Average** column. But the
chart shows that they get better more and more slowly:

![Six lines of the error: the larger the teacher, the slower it falls](../docs/screenshots/discovery_at_scale.svg)

The chart has the first run for each teacher.

## Your own copy

The working folder has a folder for each teacher, such as `48-hidden`. In it are `teacher.json`, the
`champion.json` of its first run, and the questions with their answers, in `data` and `new`.

Things to try in [discovery_at_scale.rs](discovery_at_scale.rs):

- Remove `"trainPerGen": 0` from `OPTIONS`. Then NEAT-AI also trains a few networks in every
  generation, which is its own choice, and far fewer generations are needed. The numbers then differ
  a little from run to run.
- Raise `iterations` to give the largest teachers more time.
- Change `costOfGrowth` from 0 to 0.0001. Then a network has to earn its neurons and synapses.
