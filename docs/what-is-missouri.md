<!-- metadata
title: "States, paths, and comparison"
description: "Why saved directories and command paths make a test suite"
type: explanation
-->

# States, paths, and comparison

A command-line program often leaves files behind. Its behavior includes which files it creates, what it changes, and what it leaves untouched. missouri makes those results visible as directories in the test suite.

A state holds the expected files at one point. A transition names a command and the state its result must match. It claims that the command exits 0 and produces those files.

Each path starts from a root, a state without incoming transitions, or an explicit entrypoint. missouri copies that state's files into a temporary directory. Paths run at the same time, with separate copies.

## Why save directories?

Saved directories make expectations available for inspection without executing test code. These saved test inputs and expectations are often called fixtures. A reviewer can compare a configuration file before and after a command, or see that a generated file is missing from the expected result. A change to the saved files changes the test's claim.

This suits tools that initialize projects, edit configuration, or generate documents. It complements unit tests: a unit test can explain which function is wrong, while a directory comparison shows that the assembled command produced the wrong result.

The expected directory is not an automatic record of acceptable behavior. Copying a failing result into the fixture can preserve a defect. The intended behavior must decide which side of a mismatch needs repair.

## A graph describes the cases

One source can lead to several outcomes. An initialized project might accept an edit or a delete command. Branching lets those cases share the saved starting state while running independently. Several paths can also reach the same expected result.

In a chain, such as `clean → built → extended`, the second command receives what the first command actually produced. Comparing the intermediate result does not replace it with the saved `built` directory. That distinction matters when an earlier command leaves something the later command uses.

An entrypoint changes the claim. It starts a new path from a saved fixture, so a path that ends at that boundary no longer proves the whole sequence. This can reduce repeated setup, but it also reduces the sequence being tested.

The state directories alone do not establish coverage. The executable paths do. A state on no path is skipped without a message, and a transition back to a visited state does not run. The [configuration reference](config-format.md#state-fields) defines these boundaries; the [cases guide](how-to-add-cases.md) verifies the paths after an edit.

## Files and assertions answer different questions

Directory comparison checks the result left on disk. An assertion can ask a different question, such as whether a query prints the expected value or whether an invalid invocation gives its intended error. These checks can share the same state without repeating the command that created it.

A command assertion in a normal run checks the actual command result. An assertion-only run checks saved files. Passing the second does not prove that the program can produce those files. Conversely, skipping assertions can leave a valid file tree with an incorrect query response.

Read-only assertions keep these responsibilities separate. A command assertion that writes a file can change the input to the next transition. An agent assertion runs against the saved state and always leaves its verdict file there; added write tools can alter the expected files too.

## Comparison has a boundary

File bytes are a useful default when the result should be stable. They are less useful for timestamps or generated identifiers. Ignoring the whole file discards meaningful differences along with the changing field. A comparator can instead remove that field from both inputs and compare what remains.

The comparison is not a full filesystem-equivalence test. Permissions and symbolic-link identity need separate checks. Nor does declaring environment variables observe exports inside the child process: missouri compares configuration values, not the shell's changing state. The [reference](config-format.md#files-and-command-environment) specifies what is covered.

## Reproducibility is not isolation

Temporary directories keep separate paths' working files apart. Clearing most environment variables makes dependencies more explicit. Neither prevents a host command from reaching other files or the network, and a shared service or an agent verdict can still be shared mutable state.

The host PATH also remains a dependency. A command name can resolve to an older installed binary, even after a build succeeds. A wrapper that names the build output connects the test to the source under review. Variables come from the configuration; missouri does not inherit them from CI.

## Judgment has a different role

An exact output check gives a repeatable answer to a narrow question. An agent can judge a broader requirement, such as whether instructions explain enough for their reader, but its judgment can differ between runs with unchanged files. It also introduces sign-in, cost, and verdict-file handling.

The saved state that the agent reads equals the new output only for files compared byte for byte. If a file is ignored or accepted by a comparator, the judgment concerns its saved version, not what the command produced. An agent assertion can assess a saved document, but it cannot validate new wording that the file comparison lets change.

Use deterministic checks for properties you can specify precisely. Reserve judgment for the remaining requirement, with a prompt that states what would fail. The [agent guide](how-to-use-agent-assertions.md) describes the execution limits.
