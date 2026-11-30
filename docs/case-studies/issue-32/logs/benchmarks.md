| Nodes | Insertion order | Structure | Update ns/op | Relative | Search ns/op | Storage B | Update/search heap B |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1000 | Ascending | Recursive SBT | 287 | 1.000× | 41 | 24056 | 0 |
| 1000 | Ascending | Iterative SBT | 222 | 0.771× | 37 | 24056 | 0 |
| 1000 | Ascending | Absolute circular list | 2 | 0.009× | — | 16064 | 0 |
| 1000 | Ascending | Relative circular list | 3 | 0.013× | — | 40088 | 0 |
| 1000 | Descending | Recursive SBT | 227 | 1.000× | 42 | 24056 | 0 |
| 1000 | Descending | Iterative SBT | 215 | 0.950× | 41 | 24056 | 0 |
| 1000 | Descending | Absolute circular list | 2 | 0.012× | — | 16064 | 0 |
| 1000 | Descending | Relative circular list | 3 | 0.017× | — | 40088 | 0 |
| 1000 | Shuffled | Recursive SBT | 277 | 1.000× | 59 | 24056 | 0 |
| 1000 | Shuffled | Iterative SBT | 281 | 1.012× | 58 | 24056 | 0 |
| 1000 | Shuffled | Absolute circular list | 2 | 0.010× | — | 16064 | 0 |
| 1000 | Shuffled | Relative circular list | 4 | 0.014× | — | 40088 | 0 |
| 1000 | Hot/cold | Recursive SBT | 225 | 1.000× | 47 | 24056 | 0 |
| 1000 | Hot/cold | Iterative SBT | 222 | 0.988× | 45 | 24056 | 0 |
| 1000 | Hot/cold | Absolute circular list | 2 | 0.012× | — | 16064 | 0 |
| 1000 | Hot/cold | Relative circular list | 4 | 0.018× | — | 40088 | 0 |
| 10000 | Ascending | Recursive SBT | 302 | 1.000× | 57 | 240056 | 0 |
| 10000 | Ascending | Iterative SBT | 282 | 0.935× | 56 | 240056 | 0 |
| 10000 | Ascending | Absolute circular list | 2 | 0.008× | — | 160064 | 0 |
| 10000 | Ascending | Relative circular list | 3 | 0.012× | — | 400088 | 0 |
| 10000 | Descending | Recursive SBT | 293 | 1.000× | 57 | 240056 | 0 |
| 10000 | Descending | Iterative SBT | 281 | 0.959× | 57 | 240056 | 0 |
| 10000 | Descending | Absolute circular list | 2 | 0.008× | — | 160064 | 0 |
| 10000 | Descending | Relative circular list | 3 | 0.012× | — | 400088 | 0 |
| 10000 | Shuffled | Recursive SBT | 397 | 1.000× | 95 | 240056 | 0 |
| 10000 | Shuffled | Iterative SBT | 391 | 0.986× | 100 | 240056 | 0 |
| 10000 | Shuffled | Absolute circular list | 2 | 0.007× | — | 160064 | 0 |
| 10000 | Shuffled | Relative circular list | 4 | 0.011× | — | 400088 | 0 |
| 10000 | Hot/cold | Recursive SBT | 293 | 1.000× | 66 | 240056 | 0 |
| 10000 | Hot/cold | Iterative SBT | 254 | 0.869× | 60 | 240056 | 0 |
| 10000 | Hot/cold | Absolute circular list | 2 | 0.009× | — | 160064 | 0 |
| 10000 | Hot/cold | Relative circular list | 3 | 0.013× | — | 400088 | 0 |
