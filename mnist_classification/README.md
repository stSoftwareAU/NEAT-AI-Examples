# 🔢 MNIST: two ways to learn to read

A network can learn by trying: change something, and keep it when it helps. It can also learn by
calculating: work out which way each weight should go, and move them all a little. NEAT-AI does
both, and calls them evolution and training. Here the same small network learns to read handwritten
digits, once in each way:

![Forty handwritten digits, and under each what the network reads. Most are wrong at first, and nearly all are right at the end](../docs/screenshots/mnist_classification.svg)

Nobody tells the network what a digit looks like. It gets 60,000 pictures with the right answer to
each, and is then checked on 10,000 others. MNIST (Modified National Institute of Standards and
Technology) is the name of these pictures. Since 1998 nearly everyone who builds a program that
reads has tried it on them.

## Why calculating wins here

The network has 944 synapses, and a bias (a number that is added) in each of its 26 neurons. That
makes 970 numbers to get right.

Evolution changes a few of them, without knowing which way is good. Then it reads 60,000 pictures to
find out whether that helped. Mostly it didn't.

Training looks at a few pictures, and calculates for every one of the 970 numbers which way makes
the error smaller. So each picture says something about all of them at once.

Why would anyone evolve, then? Because calculating needs two things: a right answer for every
question, and a network whose shape somebody chose. In a game there is no right answer for each
move, only a result at the end, and [Snake](../snake_game/README.md) and
[Cart-Pole](../cart_pole/README.md) learn that way. And only evolution changes the shape. It adds
and removes neurons and synapses, as in [Discovery](../discovery/README.md).

So NEAT-AI mixes the two: while it evolves on recorded data, it also trains some of the networks.
This example turns that off (`trainPerGen` is 0) to show each by itself.

## What happens

1. **The pictures** are in [`digits.rs`](digits.rs). It downloads them the first time, about 11 MB,
   and checks that they are the right ones. A picture is 28 dots wide and high. Each 4 by 4 dots
   become one, so the network sees 7 by 7 numbers, from 0 where there is no ink to 1 where it is all
   ink.
2. **Make** a network with 49 inputs, 16 hidden neurons and an output for each digit. What it reads
   is the digit with the largest output. Its weights are random.
3. **Evolve** it for a minute, without any training.
4. **Train** the first network again, without any evolution.
5. **Check** which digits the trained one mixes up.
6. **Draw** a film of what it read while it was trained.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example mnist_classification
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes about two minutes.

## What you will see

```text
🔢 MNIST: two ways to learn to read

Right about 10000 new digits:
The first network                   10.5%
A minute of evolution alone         29.8%
27 seconds of training alone        91.0%

What the trained network mixes up most:
  4 read as 9:  80 times
  7 read as 9:  58 times
  3 read as 8:  54 times
  5 read as 3:  38 times
  3 read as 5:  33 times

The networks and a film are in .mnist-classification.
```

A 4 that is closed at the top looks like a 9, and so do some sevens. People mix them up too.

On the same computer training gives the same network every time. Evolution is over after a minute,
so a faster computer gets further.

## How far does it reach?

Five runs of each kind, which differ only in the seed, read this share of the new digits:

| The network learns by             | the run in the middle | the best | the worst |
| --------------------------------- | --------------------- | -------- | --------- |
| evolution alone, for a minute     | 31.4%                 | 47.7%    | 26.2%     |
| evolution that also trains, 1 min | 74.3%                 | 76.3%    | 73.7%     |
| training alone, about half of one | 90.8%                 | 91.0%    | 88.9%     |

Whoever guesses is right about 10%.

The second row is the first of the "Things to try" below.

A network this small can't read everything. Much larger ones, which see all 784 dots, get more than
99% right.

## The files

| File                                                 | What it is                                                               |
| ---------------------------------------------------- | ------------------------------------------------------------------------ |
| [`mnist_classification.rs`](mnist_classification.rs) | The program: evolving, training, checking and the film, with its tests   |
| [`digits.rs`](digits.rs)                             | The pictures: downloading, checking and reading them, with their tests   |
| [`../common/trainer.rs`](../common/trainer.rs)       | How a program hands a network to the trainer, shared with other examples |

A run writes to the hidden folder `.mnist-classification/`: the pictures in `downloads/`, the same
pictures in NEAT-AI's own format in `data/training.bin`, both networks (`evolved.json` and
`trained.json`) and `film.svg`. Delete the folder to start again.

## Things to try

- Let NEAT-AI mix the two ways: in `OPTIONS`, set `trainPerGen` to 3 and add
  `"trainingSampleRate": 0.02`.
- Is bigger better? In `first_network`, replace `neurons: 16` by 64. In our run it read 90.0%, no
  more than the small one, and trained four times as long.
- Let it see more: set `ACROSS` in `digits.rs` to 14, so that it has four times as many inputs. Our
  run only got to 71.9% that way. What does it take to make use of them?
- Evolve for an hour: set `timeoutMinutes` to 60.

## Where the pictures come from

Yann LeCun, Corinna Cortes and Christopher Burges made MNIST from forms that were filled in by
workers of the United States Census Bureau and by high school students. Google keeps the copy that
this example downloads.
