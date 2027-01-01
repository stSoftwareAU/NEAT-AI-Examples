# 📈 Stock Market: it looks good, but is it?

Will the next month on the stock market be a good one? A small network learns from a hundred years
of prices, and is then right about 58% of the later months, which it never saw. A coin is right
about 50%. That looks good. This example shows how to find out that it isn't:

![A price that only chance moves, with a line for the average of each month. Below it, the good and the bad months come in groups for the averages, and mixed for the last days of the months](../docs/screenshots/stock_market.svg)

**This is a lesson about checking results, not investment advice.** Nothing here can forecast a
price.

## Too good to be true

Many clever programs find something in old prices. Most of them find it in the way the data was
made. So before you believe a good result, ask the same network about something where there is
nothing to find. If it is as good there, it didn't find what you hoped for.

Here that is a market of chance: each day a random number moves the price up or down by up to 2%.
Nobody can forecast that. Yet the network is right about 57% of its months.

The reason is in the prices. The best known record of the American stock market goes back to 1871,
and its price for a month is **the average of the month's days**. Look at the film. When the price
rose during a month, it ends the month above that month's average. So the next month starts above
it, and its average will probably be higher too, whatever chance does next. Good months follow good
ones, and bad ones follow bad ones.

The price for a month could also be that of its last day. In the same market of chance, the same
network is then right about 50% of the months. There was nothing to find after all.

And nobody can make money with the 57%. To gain from it, you would have to buy at last month's
average, and when a month is over, its average is a price of the past. Statisticians have known this
trap since 1960, and call it the Working effect, after Holbrook Working.

## What happens

1. **The markets** are in [`market.rs`](market.rs): the real one, which is in
   [`prices.csv`](prices.csv), and the ones of chance. The network sees how good each of the last
   ten months was, and says whether the next one will be better than usual. What is usual is the
   month in the middle, when the sixty months before are sorted. So about half of all months are
   better.
2. **Evolve** a network on the first 70% of the months, until 1981. The first network has hidden
   neurons and random weights. It is over after 60 generations.
3. **Check** it on the later months, next to two rules that need no network: "the same again", and
   always yes.
4. **Doubt** it: ask it about 20 markets of chance, with averages and with last days.
5. **Ask** it which of the ten months it goes by.
6. **Draw** a film of a market of chance.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example stock_market
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
📈 Stock Market: it looks good, but is it?

Will the next month be better than usual?     right      of months
The months it learned from                    60.8%           1252
The later months                              58.5%            542
Without any network, in the later months
Say that it's the same again                  57.9%            542
Always say yes                                50.7%            542

The same network, asked about 20 markets of chance
A month's price is the average of its days    57.0%          35880
A month's price is that of its last day       50.5%          35880

Which months does it go by?
 1 months ago: +0.16 ▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒
 2 months ago: -0.05 ▒▒▒▒▒
 3 months ago: -0.01 ▒
 4 months ago: +0.06 ▒▒▒▒▒▒
 5 months ago: -0.00 
 6 months ago: +0.01 ▒
 7 months ago: -0.02 ▒▒
 8 months ago: +0.05 ▒▒▒▒▒
 9 months ago: +0.01 ▒
10 months ago: +0.02 ▒▒

The champion and a film of a market of chance are in .stock-market.
```

The network isn't wrong about the real market, and it isn't just lucky: 542 months are too many for
luck. It found something that is really in the numbers. It is only not what we asked for, and it is
of no use.

Look at **which months it goes by**. The last one counts far more than any other. That is the rule
"the same again", and the rule does as well without any evolution. A simple rule next to a network
is always worth a line of code.

Does that mean that the real market is like chance? This data can't tell. All it can tell is that a
result like this one is no reason to think otherwise.

On the same computer the runs are always the same. Another kind of processor rounds some numbers
differently, and can take evolution another way.

## How far does it reach?

24 runs, which differ only in the seed, gave these:

| Right about                                  | the run in the middle | the best | the worst |
| -------------------------------------------- | --------------------- | -------- | --------- |
| the months it learned from                   | 58.8%                 | 61.3%    | 56.1%     |
| the later months                             | 57.6%                 | 60.3%    | 52.2%     |
| markets of chance, with averages             | 56.0%                 | 57.4%    | 53.0%     |
| markets of chance, with the month's last day | 50.4%                 | 50.9%    | 49.9%     |

Not one of the 24 networks found anything in the last days of the months, and every one of them
found something in the averages.

Runs ten times as long don't help. In the middle of 24 of them, a network is right about 64.4% of
the months it learned from, and about 56.6% of the later ones. The longer it learns, the more it
knows the old months by heart. That is why the later months are the ones to look at.

## Questions to ask about a good result

- **Is it as good where there is nothing to find?** Make such data in the same way as the real data,
  averages and all.
- **Would a simple rule do as well?** Here "the same again" does.
- **Did it see the answers?** What is usual for a month comes from the months before it. If it came
  from all months, each question would hold a little of the future.
- **Could you use it?** An average is known when its month is over, and then it's too late to buy at
  it.

## The files

| File                                 | What it is                                                                   |
| ------------------------------------ | ---------------------------------------------------------------------------- |
| [`stock_market.rs`](stock_market.rs) | The program: evolving, checking, doubting and the film, with its tests       |
| [`market.rs`](market.rs)             | The markets and the questions about them, with their tests                   |
| [`prices.csv`](prices.csv)           | The price of each month from January 1871 to May 2026                        |
| `.stock-market/`                     | Made by the run: the lessons, `champion.json` and `film.svg`. Git ignores it |

The prices are those of the S&P 500 index and of the indexes before it. The economist Robert Shiller
collected them for his book _Irrational Exuberance_, and the months since July 2023 are from the
Federal Reserve Bank of St. Louis. They come from the
[S&P 500 dataset on DataHub](https://github.com/datasets/s-and-p-500), which is in the public domain
([PDDL](https://opendatacommons.org/licenses/pddl/)).

## Things to try

- In `market.rs`, let `averages` take the average of the first and the last day of a month only. Is
  the network still right more often than a coin?
- Ask about two months ahead instead of one. What the averages have in common is gone then.
- In `on_chance`, let the price rise a little every day. What does that change, and what not?
- If you find prices of another market, look up first whether they are averages.
