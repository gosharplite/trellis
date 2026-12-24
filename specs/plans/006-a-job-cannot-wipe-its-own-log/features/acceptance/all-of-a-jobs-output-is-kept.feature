Feature: All of a job's output is kept

  Rule: a job cannot empty its own output

    Example: a script that writes to its standard error by its name
      Given a job is running
      When it prints two lines
      And it writes a line to its standard error by its name
      And it prints a last line and ends
      Then the report to the agent holds all four lines, in their order
      And so does the file with the job's output

    Example: a job that cuts its standard output to nothing
      Given a job is running
      When it prints two lines
      And it cuts its standard output to nothing
      And it prints a last line and ends
      Then the report to the agent holds all three lines, in their order

  Rule: a job outlives a trellis that is killed, with its output

    Example: trellis crashes while a job runs
      Given a job is running
      When trellis is killed
      And the job goes on writing for a second and ends
      Then the file with the job's output holds everything it wrote after the kill
      And nothing is left of what copied its output

  Rule: what a job says while it is ended is kept

    Example: a job with last words
      Given a job that prints a line when it is asked to end
      When the terminal closes
      Then the file with the job's output holds that line
      And nothing that trellis started is still running
