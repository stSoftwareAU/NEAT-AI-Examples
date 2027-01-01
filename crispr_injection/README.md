# 🧬 CRISPR injection: give evolution what you know

Evolution finds the structure of a network by luck. But sometimes you know a part of it already.
Then you can save evolution the search.

CRISPR (Clustered Regularly Interspaced Short Palindromic Repeats) is a way to edit the genes of
living things. NEAT-AI borrows the name: you design a few neurons and synapses, called a piece of
**DNA**, and NEAT-AI puts them into the networks of a run.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** A network made by hand, the _teacher_, answers 256 random questions. It has
   two inputs, and what its answer depends on most is which of the two is larger.
2. **Read the DNA.** There are two pieces, each in a file of its own:
   - [`compare.json`](compare.json) is a good idea: two neurons that compare the inputs, one each
     way round.
   - [`wave.json`](wave.json) is a wrong one: a neuron that goes up and down in waves as the first
     input grows.
3. **Evolve** ten networks with no DNA, ten with the wrong idea and ten with the good one. Each run
   stops when the mean squared error is at most 0.001, or after 300 generations.
4. **Evolve once more** with both pieces, for as long as it takes to make almost no error. Save the
   champion and two charts.

```mermaid
flowchart LR
    B["🏆 Best network"] --> C["📋 A copy"]
    D["🧬 Your DNA"] --> E["✂️ The copy gets<br/>the new neurons"]
    C --> E
    E --> P["👥 The population"]
    P --> Q{"Is it<br/>better?"}
    Q -- yes --> B
    Q -- no --> G["It dies out"]
```

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example crispr_injection
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes about a minute.

## What you will see

```text
🧬 CRISPR injection: give evolution what you know

10 runs of each kind, of 300 generations at most:

               Error down to 0.001   Mean generations   Mean error
no DNA                  0 of 10                300       0.0056
a wrong idea            0 of 10                300       0.0055
a good idea            10 of 10                 73       0.0010

Evolving with both ideas until almost no error is left...
  Generations:  409
  Error:        0.0000100
  The champion has 2 neurons from the good idea and 0 from the wrong one

The network and the charts are in .crispr-injection.
```

With the good idea every run gets there, and without it none does. This is the chart of the first
run of each kind, `.crispr-injection/with_and_without.svg`. The scale is logarithmic:

![With the good idea the error falls to 0.001 in a few dozen generations. Without it, and with the wrong one, it is still several times as large after 300](../docs/screenshots/crispr_injection.svg)

**A wrong idea does little harm.** NEAT-AI puts the DNA into a copy of its best network, and the
copy has to prove itself like any other. It costs one place in the population for each generation.

The runs of the third step are the same on every computer of the same kind. The last one isn't,
because how much it trains depends on how fast your computer is. It took between 145 and 409
generations here.

The last run is summed up in another chart, `.crispr-injection/evolution_summary.svg`:

![What the last run started with and what it came to](../docs/screenshots/crispr_injection/evolution_summary.svg)

## How to write DNA

DNA is a small piece of a network, in JSON. This is all of `wave.json`:

```json
{
  "id": "wave",
  "mode": "insert",
  "neurons": [{ "type": "hidden", "uuid": "wave", "squash": "SINE", "bias": 0 }],
  "synapses": [
    { "fromUUID": "input-0", "toUUID": "wave", "weight": 6 },
    { "fromUUID": "wave", "toUUID": "output-0", "weight": 3 }
  ]
}
```

- `id` is its name. NEAT-AI tags every neuron and synapse that it puts in with that name, which is
  how the program counts them in the champion. It doesn't put the same DNA into a network twice.
- With the `mode` `insert` the new neurons go in front of the outputs, which stay as they are. With
  `append` they go behind the outputs, which become hidden neurons, and the DNA brings new outputs.
- The synapses can use the inputs (`input-0`, `input-1`), the outputs (`output-0`) and the new
  neurons. The weights are only a start, because evolution goes on to change them.

The numbers in `compare.json` have a trick. Its two neurons cancel each other out exactly, so a
network that gets them answers as it did before. That way the DNA can't make a good network worse.
It only gives evolution something to work with, and the smallest change to one of the weights puts
it to use.

The program hands the DNA to NEAT-AI as `setup.dna`. NEAT-AI tries one piece in each generation, in
turn. The option `maxCRISPRsPerGeneration` changes that.

## The files

Everything that the program writes is in `.crispr-injection`, which git ignores:

- `with_and_without.svg`: the chart of a run of each kind.
- `data/training.bin`: the questions and answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
- `champion.json`: the network that the last run found.
- `evolution_summary.svg`: the chart of the last run.

The program is [`crispr_injection.rs`](crispr_injection.rs).

## Things to try

- Change a weight in `compare.json` so that its two neurons no longer cancel out. Does it still
  help?
- Write a third piece of DNA with one neuron that compares the inputs, and run it against the other
  two.
- Set `targetError` in `TO_THE_END` and `TARGET_ERROR` to 0.000001, and the time limit to ten
  minutes. How much longer does the last bit take?
- After this, run [Intelligent Design](../intelligent_design/README.md), where NEAT-AI looks for
  improvements in a network by itself.
