//! Draft
use std::error::Error;
use std::path::Path;
use neat_ai::evolve::{Judge, Setup, evolve, events::{Note, Happening}};
use neat_ai::neat_core::Creature;
use neat_ai_examples::{by_hand, training_data};
fn main() -> Result<(), Box<dyn Error>> {
    let folder = Path::new(".mcmc-acceptance");
    let t = by_hand::network(3, &[("hidden-0","TANH",0.6),("hidden-1","LOGISTIC",-0.4),("hidden-2","TANH",0.2),("output-0","LOGISTIC",0.0)],
      &[("input-0","hidden-0",3.0),("input-1","hidden-0",-2.4),("input-1","hidden-1",3.5),("input-2","hidden-1",1.8),("input-0","hidden-2",-2.5),("input-2","hidden-2",2.2),("hidden-0","output-0",3.2),("hidden-1","output-0",-2.7),("hidden-2","output-0",2.8)])?;
    training_data::write(&t, 256, 21_521_521, &folder.join("data/training.bin"))?;
    let options = std::env::var("O")?;
    let n = neat_ai::random::Numbers::new(Some(7));
    let first = Creature::new(3, 1, &mut || n.next())?;
    let ended = evolve(Setup::new(options.parse()?, Judge::Data(folder.join("data"))), first, Vec::new(), |note| match note {
        Note::Line(l) if l.text.contains("MCMC] Gen") => println!("{}", l.text),
        Note::Event(e) => if let Happening::GenerationComplete(g) = e.what { println!("{} {:?} {}", g.generation, g.mutation_operators.mcmc, g.best_fitness) },
        _ => {}
    })?;
    let o = ended.result?;
    if let Some((b,_)) = &ended.best { let s=b.structure(); let w:Vec<f64>=s.synapses.iter().map(|x|x.weight.abs()).collect(); let big=w.iter().cloned().fold(0.0,f64::max); println!("W mean {:.3} max {:.2} n {}", w.iter().sum::<f64>()/w.len() as f64, big, w.len()); }
    println!("END {} {} {:?}", o.generation, o.error, ended.best.map(|b| b.0.structure().neurons.len()));
    Ok(())
}
