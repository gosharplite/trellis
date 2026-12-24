Feature: A patient check is as sharp as before

  Rule: the check of a turn that writes without end still holds trellis to its limit

    Example: more lines wait than the limit
      Given trellis lets more lines of a turn wait than its limit
      When the check of a turn that writes without end is run
      Then the check fails

    Example: the turn goes on writing while nothing is shown
      Given trellis does not make a turn wait for the screen
      When the check of a turn that writes without end is run
      Then the check fails

  Rule: the check that nothing is still running still counts every process

    Example: a process outlives trellis
      Given a process of a turn that is not ended with trellis
      When the check that nothing trellis started is still running is run
      Then the check fails
