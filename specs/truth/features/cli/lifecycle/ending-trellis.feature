Feature: Ending trellis

  Rule: everything trellis started ends with its terminal

    Example: a turn and a job are running
      Given a turn is running while job 1 is running
      When the terminal closes
      Then within 5 seconds nothing that trellis started is still running

  Rule: what an ended job or turn has left behind ends with trellis

    Example: a job that started a server
      Given job 1 has ended and left a process behind
      When the terminal closes
      Then within 5 seconds nothing that trellis started is still running

    Example: a turn that started a server in a process group of its own
      Given a turn has ended and left a process behind in a process group of its own
      When the terminal closes
      Then within 5 seconds nothing that trellis started is still running

  Rule: a turn that never stops writing does not hold up the end

    Example: a tool that prints without end
      Given a turn is running that prints without end
      When the terminal closes
      Then within 5 seconds nothing that trellis started is still running

  Rule: what ran when the terminal closed is kept as cut off

    Example: one job
      Given job 1 is running
      When the terminal closes
      Then the kept state lists job 1 as "cut_off"

    Example: one turn
      Given a turn is running for the prompt "look after the garden"
      When the terminal closes
      Then the kept state lists the prompt "look after the garden" as "cut_off"

  Rule: leaving with nothing running ends trellis at once

    Example: a quiet conversation
      Given a conversation is open on the workspace "garden"
      When the operator asks to leave
      Then trellis has ended with exit code 0

  Rule: leaving while a job is running is asked for twice

    Example: the first time
      Given job 1 is running
      When the operator asks to leave
      Then the screen shows "still running: 1 job"
      And trellis is still open

  Rule: when something else has started since the question, leaving is asked for again

    Example: the agent has started a job
      Given a turn is running for the prompt "look after the garden"
      And the operator has asked to leave once
      And the agent has put a long command in the background since then
      When the operator asks to leave
      Then the screen shows "still running: 1 turn and 1 job"
      And trellis is still open

    Example: a report has started a turn
      Given job 1 is running
      And the operator has asked to leave once
      And since then job 1 has ended and the turn for its report is running
      When the operator asks to leave
      Then the screen shows "still running: 1 turn"
      And trellis is still open

  Rule: asked for the second time, trellis ends what is running and leaves

    Example: the second time
      Given job 1 is running
      And the operator has asked to leave once
      When the operator asks to leave
      Then trellis has ended with exit code 0
      And within 5 seconds nothing that trellis started is still running

  Rule: trellis ends when it is told to, also when the terminal does not read

    Example: a terminal that reads nothing
      Given a turn is running whose progress the terminal does not read
      When trellis is told to end
      Then trellis ends within 5 seconds
      And within 5 seconds nothing that trellis started is still running

  Rule: what a job writes while it is being ended is in its file

    Example: a job with last words
      Given job 1 is running and will print "told to end" when it is asked to end
      When the terminal closes
      Then the output file of job 1 holds exactly these lines:
        | line        |
        | waiting     |
        | told to end |
      And within 5 seconds nothing that trellis started is still running
