Feature: trellis goes on while the terminal does not read

  Rule: the agent's work does not wait for the terminal

    Example: a job is started
      Given a turn is running
      And the terminal reads nothing of what the turn writes
      When the agent puts a long command in the background
      Then the agent gets the number of the job within 1 second
      And the job runs

  Rule: trellis ends when it is told to

    Example: the terminal never reads again
      Given a turn is running
      And the terminal reads nothing of what the turn writes
      When trellis is told to end
      Then trellis ends within 5 seconds
      And nothing that trellis started is still running

  Rule: a terminal that does not read cannot fill trellis

    Example: a line that the terminal has not taken
      Given the terminal takes nothing
      When a line of a turn is to be shown
      Then the line makes room for another only when the terminal has taken it
