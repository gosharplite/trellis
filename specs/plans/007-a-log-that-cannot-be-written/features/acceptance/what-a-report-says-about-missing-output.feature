Feature: What a report says about missing output

  Rule: a report says that output is missing only when it is

    Example: a good job after a misspelled one
      Given the start of a job has failed and left its mark
      When the next job prints a line and ends
      Then the report to the agent holds the line
      And it does not say that output is missing

  Rule: a report never keeps quiet about missing output

    Example: a file that cannot grow any more
      Given a job is running
      And the file with its output cannot grow beyond a size
      When the job prints more than that and ends
      Then the report to the agent says that output is missing, and why

    Example: nothing can be noted beside the file either
      Given a job is running
      And the file with its output cannot grow beyond a size
      And no new file can be made beside it
      When the job prints more than that and ends
      Then the report to the agent says that output is missing, and why

    Example: trellis ends before the job does
      Given a job is running
      And the file with its output cannot grow beyond a size
      And no new file can be made beside it
      And the job has printed more than that and goes on
      When trellis ends and is started again
      And the operator has sent a prompt
      Then the report to the agent says that output is missing, and why

    Example: what copies the output is killed
      Given a job is running
      When the copying of its output is killed
      And the job goes on, prints a lot and ends
      Then the job has not been held up
      And the report to the agent says that output is missing, and why

  Rule: the end of a job is told whatever became of its output

    Example: a job that starts a server while the disk is full
      Given a job is running
      And the file with its output cannot grow beyond a size
      When the copying of its output stands still for a moment
      And the job meanwhile prints more than its file can take, leaves a process behind and ends
      Then the report to the agent comes within 5 seconds, while that process is still running
      And it says that output is missing
