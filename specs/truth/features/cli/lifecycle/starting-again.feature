Feature: Starting again

  Rule: a cut-off job is shown at the next start

    Example: the terminal closed
      Given the terminal closed while job 1 was running
      When the operator starts trellis
      Then the screen shows "job 1 was cut off"

    Example: trellis was killed
      Given trellis was killed while job 1 was running
      When the operator starts trellis
      Then the screen shows "job 1 was cut off"

    Example: trellis was killed in the moment it started the job
      Given trellis was killed by the first act of job 1
      When the operator starts trellis
      Then the screen shows "job 1 was cut off"

  Rule: after trellis was killed, what was running is shown as perhaps still running, for as long as it is shown

    Example: a job
      Given trellis was killed while job 1 was running
      When the operator starts trellis
      Then the screen shows "job 1 was cut off when trellis was killed, and may still be running"

    Example: a job, at the second start after that
      Given trellis has been closed again after it was killed while job 1 was running
      When the operator starts trellis
      Then the screen shows "job 1 was cut off when trellis was killed, and may still be running"

    Example: a turn
      Given trellis was killed by the first act of the turn for "look after the garden"
      When the operator starts trellis
      Then the screen shows "trellis was killed: the cut-off turn may still be running"

  Rule: nothing runs by itself at the next start

    Example: a job was cut off
      Given the terminal closed while job 1 was running
      When the operator starts trellis
      Then no further turn runs
      And job 1 has not been started again

  Rule: the agent gets the report of a cut-off job after the operator's first prompt

    Example: the first prompt after a cut
      Given trellis is open again after job 1 was cut off
      When the operator sends the prompt "hello again"
      Then turns run for these prompts, in this order:
        | prompt          |
        | hello again     |
        | report of job 1 |

  Rule: the report of a cut-off job says that it was cut off

    Example: the first prompt after a cut
      Given trellis is open again after job 1 was cut off
      When the operator sends the prompt "hello again"
      Then the report gives the command of job 1, the result "cut off" and the file with its output

    Example: trellis had been killed
      Given trellis is open again after it was killed while job 1 was running
      When the operator sends the prompt "hello again"
      Then the report gives the command of job 1, the result "cut off when trellis was killed; it may still be running" and the file with its output

  Rule: a report that was still waiting is delivered after the operator's first prompt

    Example: a job had ended just before the terminal closed
      Given trellis is open again after the terminal closed on the waiting report of job 1
      When the operator sends the prompt "hello again"
      Then turns run for these prompts, in this order:
        | prompt          |
        | hello again     |
        | report of job 1 |

  Rule: a prompt that was not run is shown and not run

    Example: a prompt was waiting
      Given the terminal closed while the prompt "and then the pond" was waiting
      When the operator starts trellis
      Then the screen shows "not run: and then the pond"
      And no further turn runs

  Rule: a prompt whose turn was cut off is shown and not run again

    Example: a turn was running
      Given the terminal closed while the prompt "look after the garden" was running
      When the operator starts trellis
      Then the screen shows "cut off: look after the garden"
      And no further turn runs

    Example: trellis was killed in the moment it started the turn
      Given trellis was killed by the first act of the turn for "look after the garden"
      When the operator starts trellis
      Then the screen shows "cut off: look after the garden"
      And no further turn runs

  Rule: a report whose turn was cut off is shown and not delivered again

    Example: trellis was killed in the moment it started the turn
      Given trellis is open again after it was killed by the first act of the turn for the report of job 1
      When the operator sends the prompt "hello again"
      Then turns run for these prompts, in this order:
        | prompt      |
        | hello again |
      And the screen shows "cut off: the turn for the report of job 1"
      And the screen shows "trellis was killed: the cut-off turn may still be running"

    Example: the terminal closed
      Given trellis is open again after the terminal closed during the turn for the report of job 1
      When the operator sends the prompt "hello again"
      Then turns run for these prompts, in this order:
        | prompt      |
        | hello again |
      And the screen shows "cut off: the turn for the report of job 1"

  Rule: a state that cannot be read stops the start and is left as it is

    Example: a damaged file
      Given the kept state of the chosen workspace is damaged
      When the operator starts trellis
      Then the command is refused with a line that names "state.json"
      And the kept state is unchanged

  Rule: a workspace that is served is refused to a second trellis

    Example: a second terminal
      Given a conversation is open on the workspace "garden"
      When the operator starts a second trellis on the same workspace
      Then the command is refused with a line that names "already"

  Rule: a refused second trellis does not disturb the first

    Example: the first conversation goes on
      Given a second trellis has been refused on the workspace of the open conversation
      When the operator sends the prompt "still there?"
      Then the reply to "still there?" appears after the prompt
