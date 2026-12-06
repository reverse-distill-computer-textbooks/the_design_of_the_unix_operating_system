# Buffer and descriptor models

These dependency-free teaching examples use only tiny values held in their own process. They do not call an actual kernel interface, inspect another process, access privileged resources, or reconstruct the historical System V kernel.

```sh
python3 labs/unix_objects.py > /tmp/bach-python.txt
rustc --edition=2021 labs/unix_objects.rs -o /tmp/bach-lab
/tmp/bach-lab > /tmp/bach-rust.txt
diff -u /tmp/bach-python.txt /tmp/bach-rust.txt
```

The cache uses a single clean LRU order rather than Bach’s concurrent hash and free lists. Its independent oracle reconstructs the resident set and evicted block for each prefix of the trace. Across all traces of lengths 0–6 over three blocks and capacities 1–3, the model and oracle compare 3,279 cases. For accesses 0,1,0,2 with capacity two, only the third access hits and block 1 is evicted.

The descriptor demo creates two independent opens of one string and duplicates the first descriptor. Its manually derived oracle is aba: first reads a, duplicate continues at b despite the original handle closing, separate open starts at a. The same shared description sees c then EOF. This toy omits flags, concurrent opens, permission policy, reuse and physical cleanup.

## Edition and section map

Maurice J. Bach, *The Design of the UNIX Operating System*, first edition, Prentice Hall, 1986, ISBN 9780132017992. [Publisher record and chapter contents](https://www.pearson.com/en-us/subject-catalog/p/design-of-the-unix-operating-system/P200000009243/9780132017992); [1986 catalog record](https://books.google.com/books/about/The_Design_of_the_UNIX_Operating_System.html?id=BmNKnwEACAAJ). The detailed section order was cross-checked against the contents pages of the original edition. Numbered ranges map to source section order; topical headings, prose, checks and labs are original. The guide covers the 13 numbered instructional chapters, not the system-call reference appendix.
