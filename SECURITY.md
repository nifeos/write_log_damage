# Security policy

A security report here is about shipped code: a way to make the crate corrupt memory it confines,
spend unbounded resources, or verify a property that does not hold. Report through GitHub's
private vulnerability reporting, which this repository has enabled. What you get back is a real
person reading the report, not a triage queue.

Two facts about how this code is written are worth knowing before you read it. Most of it was
written by AI agents working in parallel, with one human reviewing the design and the
outcomes. Where a property the crate claims is carried by a proof harness in the tree, the harness
carries a falsification patch that shows what turns it red, or a stated reason it cannot; a report
that contradicts a harness is also a bug in the harness, and both halves are interesting.

## Supported versions

Before the first release, the default branch is the supported version. After the first release, the
newest release is the supported version. A fix to this crate lands on the default branch before the
first release, and as a version bump you can take after it. The shared workflows fail a call at an
older template release, and Dependabot proposes the crate's dependencies weekly, 7 days after each
release and at once for a security fix.
