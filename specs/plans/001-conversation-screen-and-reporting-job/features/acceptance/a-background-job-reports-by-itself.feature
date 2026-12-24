Feature: A background job reports by itself

  Rule: the end of a job starts a turn without the operator typing

    Example: a job outlives the turn that started it, and fails
      Given an open conversation
      When the operator asks for a long check in the background
      And the agent puts the check in the background
      Then the agent gets the number of the job at once
      And the turn ends while the job is still running
      When the check ends with exit code 3
      Then the screen says that job 1 has ended
      And a turn runs without the operator typing
      And its prompt says first that it is the report of job 1 and not user input
      And its prompt gives the exit code 3 and the place of the job's output
      And the agent's reply to the report appears on the screen

  Rule: a job needs a running trellis

    Example: the background command is used where no trellis runs
      Given no trellis is running
      When somebody puts a command in the background with trellis
      Then the command is refused in one line
      And nothing was started
