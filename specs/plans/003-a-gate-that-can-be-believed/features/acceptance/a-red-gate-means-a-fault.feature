Feature: A red gate means a fault

  Rule: the gate is green when trellis is right

    Example: twenty runs on the Mac
      Given the repository on the Mac
      When the gate is run 20 times one after another
      Then the gate is green every time

    Example: the same commit on Linux
      Given the repository on Linux at the same commit
      When the gate is run
      Then the gate is green

  Rule: a check waits for what it started

    Example: a turn that is slow to begin
      Given a turn whose first line comes after a second
      When the check of a turn that writes without end is run
      Then the check waits for the first line
      And the check passes

    Example: a turn that never writes
      Given a turn that writes nothing
      When the check of a turn that writes without end is run
      Then the check fails
      And it says that no line came

  Rule: what a scenario writes down is there before it is read

    Example: the number of a process that prints without end
      Given a scenario that starts a process and writes its number down a moment later
      When the terminal is closed as soon as the process prints
      Then the number is written down before the terminal is closed
      And the check that nothing is still running counts that process
