# Compare · v0.2.1

Select two entries by file order. A is the baseline. Positive change means B is larger, which can be undesirable for costs or latency. Percentages use the absolute baseline. N/A indicates an undefined result. Bookmarks last until the workspace resets.

    modelbench-cli --compare examples/demo.json 1 2
    modelbench-cli --compare examples/demo.json 1 2 1 100

The optional final pair sets a ceiling on B. Invalid or missing metrics and exceeded ceilings exit unsuccessfully. CSV uses full file order for IDs. Run cargo test --locked compare::checks to reproduce the numbered checks. The values below are for entry A of the small fixture embedded in src/compare.rs.

Nearest-rank quantiles. Run order matters for drift and warm-up. Wall time includes overhead. Standard error assumes independent runs. Demo runs are synthetic.

| ID | Capability | Expected A |
|---:|---|---:|
| 1 | Slowest tok per s | 10 |
| 2 | Peak tok per s | 40 |
| 3 | Speed spread | 30 |
| 4 | Population deviation tok per s | 11.180339887499 |
| 5 | Median absolute deviation | 10 |
| 6 | Interquartile range | 20 |
| 7 | Harmonic speed tok per s | 19.2 |
| 8 | Lower tail P10 tok per s | 10 |
| 9 | Slow runs below 80% of median | 1 |
| 10 | Peak retention % | 62.5 |
| 11 | Mean wall seconds | 3.5 |
| 12 | Fastest wall seconds | 2 |
| 13 | Slowest wall seconds | 5 |
| 14 | Wall jitter seconds | 1.11803398875 |
| 15 | Total serial seconds | 14 |
| 16 | Relative jitter % | 31.94382825 |
| 17 | Tail to median ratio | 1.42857142857 |
| 18 | Mean consecutive change seconds | 1 |
| 19 | Wall seconds per 1k tokens | 140 |
| 20 | Serial requests per minute | 17.142857142857 |
| 21 | End to end tok per s | 7.142857142857 |
| 22 | Tokens per run | 25 |
| 23 | Speed drift first to last % | 300 |
| 24 | Latency drift first to last % | 150 |
| 25 | Warm speed excluding first | 30 |
| 26 | First run overhead seconds | -2 |
| 27 | Speed vs latency correlation | 1 |
| 28 | Speed standard error | 6.45497224368 |
| 29 | Largest consecutive slowdown % | 0 |
| 30 | Best run number | 4 |
| 31 | Compare two entries | See assertion |
| 32 | Swap baseline and candidate | See assertion |
| 33 | Multi-word search | See assertion |
| 34 | Exclude multiple keywords | See assertion |
| 35 | Category isolation | See assertion |
| 36 | Differences only | See assertion |
| 37 | Increase detection | See assertion |
| 38 | Decrease detection | See assertion |
| 39 | Undefined input audit | See assertion |
| 40 | Minimum relative change | See assertion |
| 41 | Alphabetic index | See assertion |
| 42 | Rank by absolute relative change | See assertion |
| 43 | Top N report | See assertion |
| 44 | Metric bookmarks | See assertion |
| 45 | Focus on bookmarked measures | See assertion |
| 46 | Reset filters preserving selection | See assertion |
| 47 | CSV report with escaped names | See assertion |
| 48 | Markdown comparison table | See assertion |
| 49 | CLI file comparison | See assertion |
| 50 | CI absolute ceiling by metric number | See assertion |

