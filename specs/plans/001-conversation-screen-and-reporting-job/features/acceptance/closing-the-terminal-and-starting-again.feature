Feature: Closing the terminal and starting again

  Rule: everything ends with the terminal, nothing runs again by itself, and nothing is silently lost

    Example: the terminal closes while a turn and a job are running
      Given a turn is running
      And job 1 is running
      And the operator's prompt "and then the pond" is waiting
      When the terminal closes
      Then nothing that trellis started is still running
      When the operator starts trellis again on the same workspace
      Then the screen says that job 1 was cut off
      And the screen says that "and then the pond" was not run
      And no turn has run since
      When the operator types the prompt "hello again"
      Then a turn runs for "hello again"
      And after it a turn runs for the report that job 1 was cut off

  Rule: a workspace has one trellis

    Example: a second terminal
      Given trellis serves the workspace "garden"
      When the operator starts trellis on "garden" in a second terminal
      Then the second trellis refuses and says in one line that "garden" is already served
      And the first conversation goes on
