# Working in osdlc/skillwright

## Code reviews

Review pull requests on GitHub, not with a local agent. Comment `@claude review [focus]` on the pull request. The `claude` workflow runs `/craft:code-review` with the organisation's API key and posts the review on the pull request. Read the review there, answer each finding, and fix the ones that are real.

Use a local review only when the workflow cannot run, for example when the API credits have run out (the run or its reply shows the error). Say in the pull request that you reviewed locally and why.
