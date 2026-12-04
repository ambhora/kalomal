# Command line

```console
$ dice-rs --help
Random number generation

Usage: dice-rs [OPTIONS]

Options:
  -h, --help     Print help
  -V, --version  Print version
```

| Option | Meaning |
| --- | --- |
| `-h`, `--help` | print the help message; also printed when no argument is given |
| `-V`, `--version` | print the name and the version, such as `dice-rs 0.1.0` |

Any other argument is an error: the command prints the help message to standard error and exits
with status 2.
