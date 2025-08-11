# krakysnake
Taming the crankiness of the txn snake.

### Building and Running
The project can be build and run with
```
cargo run ./data/data.csv > ./data/out.csv
```
which will read in a small csv with a single account and output to `data/out.csv`.

### Testing 
A small CSV was added, using a single client id, in the `data` directory for something resembling end-to-end testing. Additionally, there are unit tests in the `account` module. The unit tests account for the behavior definied in the spec.

### Approach
The approach here prioritizes simplicity and straighforwardness, rather than creativity and cleverness. As such, it uses the `csv` crate to read the csv input file, it reads the records one-by-by which avoid a full load of the file content, and it avoids the overhead of `serde` by reading `StringRecord`s. The code here is also sync rather than async, due to the simplicity of the task. On a server or in the presence of many different inputs, async would be more justified.


### LLMs
The code it this repo was written entirely by hand. At a certain point, ChaptGPT (the web UI) was used to generate CSV's for testing against, but those files are not committed to the repo, and were eventually deleted.