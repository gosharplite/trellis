Feature: A prompt stays out of the list of processes

  Rule: nobody can read a prompt in the list of processes

    Example: the operator's prompt
      Given a turn is running for a prompt of the operator
      When somebody reads the command line of the turn
      Then the prompt is not in it

    Example: the report of a job
      Given a turn is running for the report of a job
      When somebody reads the command line of the turn
      Then the wake prompt is not in it
