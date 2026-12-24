<!-- metadata
title: "Test-writing guides"
description: "Find guides for builds, cases, comparisons, diagnosis, and CI"
type: reference
-->

# Test-writing guides

## Task guides

<a id="pattern-build-then-test-with-setup"></a>

- [Test a local build](how-to-test-a-local-build.md).

<a id="multi-step-transitions"></a>
<a id="branching"></a>
<a id="pattern-multi-command-transitions"></a>

- [Add sequences and branches](how-to-add-cases.md).

<a id="stdout-and-stderr-assertions-on-transitions"></a>
<a id="writing-assertions"></a>

- [Check exact output](how-to-check-output.md).

<a id="expecting-failure"></a>
<a id="pattern-should_fail-for-error-paths"></a>

- [Check an expected error](how-to-check-errors.md).

<a id="ignoring-paths"></a>
<a id="pattern-ignore-non-deterministic-paths-per-transition"></a>

- [Ignore files](how-to-ignore-files.md).

<a id="custom-comparators"></a>
<a id="pattern-custom-comparator-scripts-in-bin"></a>

- [Compare changing files](how-to-compare-changing-files.md).

<a id="background-services"></a>
<a id="readiness-checks"></a>
<a id="multiple-services"></a>
<a id="services-on-assertions"></a>

- [Test with a service](how-to-test-with-a-service.md).

<a id="agent-assertions"></a>
<a id="when-to-use-agent-assertions"></a>

- [Use agent assertions](how-to-use-agent-assertions.md).

<a id="debugging-failures"></a>

- [Diagnose failures](how-to-diagnose-failures.md).
- [Run in CI](how-to-run-in-ci.md).

## Reference

<a id="directory-structure"></a>
<a id="project-level-config"></a>
<a id="field-reference-projectconfig"></a>
<a id="setup-commands"></a>

[Project configuration and setup fields](config-format.md#project-fields).

<a id="writing-states"></a>
<a id="states-with-only-assertions-no-transitions"></a>

[State fields and coverage limits](config-format.md#state-fields).

<a id="writing-transitions"></a>
<a id="field-reference-transitionconfig"></a>
<a id="target-resolution"></a>

[Transition fields](config-format.md#transitions).

<a id="field-reference-assertionconfig"></a>

[Assertion fields](config-format.md#assertions).

<a id="the-bin-directory"></a>
<a id="fixture-files"></a>
<a id="dotfile-fixtures-via-dot--directories"></a>
<a id="environment-variables"></a>
<a id="the-ignore-file"></a>

[Files, ignore patterns, and command environment](config-format.md#files-and-command-environment).

<a id="shell-vs-direct-execution"></a>

[Shell and direct execution](config-format.md#setup-commands).

<a id="file-comparators"></a>
<a id="environment-variable-comparators"></a>

[File and environment comparators](config-format.md#comparators).

<a id="field-reference-serviceconfig"></a>

[Service fields](config-format.md#services).

<a id="eval-files"></a>
<a id="frontmatter-fields"></a>

[Agent evaluation files and fields](config-format.md#agent-frontmatter).

<a id="running-tests"></a>
<a id="check-modes"></a>

[Commands and run options](cli-reference.md).

<a id="network-request-comparators"></a>
<a id="network-interception"></a>
<a id="replay-mode"></a>
<a id="record-mode"></a>

[Unsupported settings](config-format.md#unsupported-settings) and [run recordings](config-format.md#recording-and-reports).

## Explanation

<a id="how-to-write-missouri-tests-as-state-graphs"></a>
<a id="entrypoints"></a>
<a id="when-to-use-assertions-vs-transitions"></a>
<a id="how-it-works"></a>
<a id="patterns"></a>
<a id="pattern-assertion-heavy-root-states"></a>

[States, paths, comparison, and isolation](what-is-missouri.md).

## Tutorial

<a id="further-reading"></a>

[Create your first suite](getting-started.md).
