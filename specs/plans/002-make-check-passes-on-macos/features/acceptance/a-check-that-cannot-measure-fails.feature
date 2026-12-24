Feature: A check that cannot measure fails

  Rule: the time of the background command is measured on every system

    Example: a shell that does not know the time in microseconds
      Given a system whose shell does not know the time in microseconds
      When the check of the time the background command takes is run
      Then the time is measured
      And the check passes because the time is under 1 second

  Rule: no measurement, no pass

    Example: the measurement is taken away
      Given the time the background command takes cannot be measured
      When the check of that time is run
      Then the check fails
      And it says that the time was not measured
