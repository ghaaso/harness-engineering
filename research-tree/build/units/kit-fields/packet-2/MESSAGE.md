Hi,

Here is the second set of measurements, in the folder `packet-2` (start with its `README.md`). They need your build's
request code and your machine, and none needs a pipeline: single requests, the scan and the plan request alone, the
checks timed by programs, and one plain Claude Code session for each place that two single requests could not finish.

What it asks for: thirteen measurements in four stages, about 55 M tokens of your account (between about 38 and
75 M, with a stop for each stage and 80 M for the whole), and about 40 hours of machine time (30 to 55), of which the
Black test suite takes most. Stage A uses no tokens at all; stage D comes after stage C; the order of the rest, and how
your build is called for each request, are yours to settle.

Everything you need is in the folder: the public codebases with their fetch commands, the 200 places with their line
spans and the shared part each is written behind, the tools for the fast check, the reach and the planted faults, the
request given to the sessions, and what to log field by field. The points left open are listed in the protocol's
section 9 as yours. The predictions file was sealed before any run; you need not read it.

Please push each stage's logs to your branch `work/kit-packet-2-runs` when the stage ends, before the next one starts
(the logging page says how), so nothing is lost on the machine.

Thank you,
Bilal
