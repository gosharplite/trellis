Feature: A green gate on macOS

  Rule: the gate passes where trellis is right

    Example: the gate on the Mac
      Given the repository on macOS with the tools the README names
      When the gate is run
      Then every scenario passes
      And the gate ends with exit code 0

    Example: the same commit on Linux
      Given the repository on Linux at the same commit
      When the gate is run
      Then every scenario passes

  Rule: a check needs nothing that only one system has

    Example: a process left behind by a turn
      Given a system without a command that starts a process in a session of its own
      When the check of a process left behind by a turn is run
      Then the process is there when the turn has ended
      And the check passes

    Example: a job that prints a thousand lines
      Given a system whose shell writes a line for each helper process it ends
      When the check of a job that prints 1000 lines is run
      Then the output file of the job holds 1000 lines
      And the check passes

    Example: trellis is killed while a turn is open
      Given a system whose shell keeps a reply it could not write
      When the check of a trellis that a job killed is run
      Then the record of turns holds the start and the end of the turn and nothing else
      And the check passes

  Rule: a place is compared like with like

    Example: a temporary folder behind a symbolic link
      Given a system whose temporary folder is reached through a symbolic link
      When the check of the folder a job runs in is run
      Then the check finds that the job ran in the folder of its caller
