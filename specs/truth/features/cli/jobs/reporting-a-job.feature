Feature: Reporting a job

  Rule: the end of a job starts a turn without the operator typing

    Example: nobody types
      Given job 1 is running
      When job 1 ends with exit code 0
      Then turns run for these prompts, in this order:
        | prompt          |
        | report of job 1 |

  Rule: the end of a job is shown

    Example: a job that fails
      Given job 1 is running
      When job 1 ends with exit code 3
      Then the screen shows "job 1 ended (exit code 3)"

  Rule: the reply to a report appears on the screen

    Example: the agent has read the report
      Given job 1 is running
      When job 1 ends with exit code 0
      Then the screen shows "reply to the report of job 1"

  Rule: the first line of a report says that it is not user input

    Example: a finished job
      Given job 1 is running
      When job 1 ends with exit code 0
      Then the first line of the report names job 1 and says that it is not user input

  Rule: a report says which job it was and how it ended

    Example: a job that fails
      Given job 1 is running
      When job 1 ends with exit code 3
      Then the report gives the command of job 1, the result "exit code 3" and the file with its output

  Rule: a job ended by a signal is reported as such

    Example: somebody killed the job
      Given job 1 is running
      When job 1 is ended by signal 9
      Then the report gives the command of job 1, the result "ended by signal 9" and the file with its output

  Rule: short output is part of the report

    Example: one line
      Given job 1 is running
      When job 1 prints "the filter is blocked" and ends
      Then the report holds the output "the filter is blocked"

  Rule: long output stays in its file

    Example: a thousand lines
      Given job 1 is running
      When job 1 prints 1000 lines and ends
      Then the report leaves the output out, and its file holds all 1000 lines

  Rule: a job that asks something on the terminal ends instead of waiting for an answer

    Example: a program that asks for a password
      Given job 1 is running
      When job 1 asks for a password on the terminal or gives up with exit code 7
      Then the screen shows "job 1 ended (exit code 7)"

  Rule: a report whose turn failed is delivered again after the operator's next prompt

    Example: the provider of the model was away
      Given the turn for the report of job 1 has failed
      When the operator sends the prompt "are you back?"
      Then turns run for these prompts, in this order:
        | prompt          |
        | are you back?   |
        | report of job 1 |

  Rule: a wake prompt cannot be read in the list of processes

    Example: the report of a job
      Given a turn is running for the report of job 1
      Then the command line of the running turn does not hold "Report of job 1"

  Rule: a job cannot wipe its own output

    Scenario Outline: a job that writes <kind>
      Given job 1 is running
      When job 1 prints two lines, writes "oops" with "<how>", prints a last line and ends
      Then the report holds exactly these lines of output, and so does its file:
        | line        |
        | first line  |
        | second line |
        | oops        |
        | last line   |

      Examples:
        | kind                                      | how                            |
        | to its standard error by its name         | > /dev/stderr                  |
        | to its standard output by its name        | > /dev/stdout                  |
        | to its standard error with another program | \| tee /dev/stderr >/dev/null |

    Example: a job that cuts its standard output to nothing
      Given job 1 is running
      When job 1 prints two lines, cuts its standard output to nothing, prints a last line and ends
      Then the report holds exactly these lines of output, and so does its file:
        | line        |
        | first line  |
        | second line |
        | last line   |

  Rule: the output of a job reaches its file also after trellis was killed

    Example: a job that goes on writing
      Given job 1 is running
      When trellis is killed, and after that job 1 prints "written after the kill", waits a second, prints "and a second later" and ends
      Then the output file of job 1 holds exactly these lines:
        | line                   |
        | written after the kill |
        | and a second later     |
      And nothing is left that copies the output of job 1

  Rule: a report says that output is missing, and why, when not all of it could be written

    Example: the output file cannot grow any more
      Given job 1 is running where no file can grow beyond 8192 bytes
      When job 1 prints 1000 lines and ends
      Then the report says that output is missing, because "File too large"

    Example: nothing can be noted beside the output file either
      Given job 1 is running where no file can grow beyond 8192 bytes
      And no new file can be made beside the output file of job 1
      When job 1 prints 1000 lines and ends
      Then the report says that output is missing, because "File too large"

    Example: trellis was killed while the job was running
      Given job 1 is running where no file can grow beyond 8192 bytes
      And no new file can be made beside the output file of job 1
      And job 1 has printed 1000 lines, and trellis was killed and is open again
      When the operator sends the prompt "hello again"
      Then the report says that output is missing, because "File too large"

    Example: the last words of a job that was cut off
      Given job 1 is running where no file can grow beyond 8192 bytes
      And no new file can be made beside the output file of job 1
      And job 1 has printed 1000 lines while trellis was ending it, and trellis is open again
      When the operator sends the prompt "hello again"
      Then the report says that output is missing, because "File too large"

    Example: a process left behind still holds the output open
      Given job 1 is running where no file can grow beyond 8192 bytes
      When job 1 prints 600 lines, leaves a process behind and ends, while the copying of its output stands still
      Then the report says that output is missing, because "File too large"

    Example: nobody copies the output any more
      Given job 1 is running
      When the copying of job 1's output is killed, and after that the job prints 5000 lines and ends
      Then the report says that output is missing, because "the copying of it ended early"

  Rule: a report does not say that output is missing when none is

    Example: a start that failed had left its mark
      Given a failed start has left the mark that output of job 1 is missing
      And job 1 is running
      When job 1 prints "the filter is blocked" and ends
      Then the report does not say that output is missing

  Rule: the end of a job is told soon, also when its last output cannot be written and a process holds it open

    Example: a job that starts a server while the disk is full
      Given job 1 is running where no file can grow beyond 8192 bytes
      When job 1 prints 600 lines, leaves a process behind and ends, while the copying of its output stands still
      Then the report of job 1 comes within 5 seconds, while the process it left behind is still running

  Rule: a job is not held up when nobody copies its output any more

    Example: a job that prints more than a pipe holds
      Given job 1 is running
      When the copying of job 1's output is killed, and after that the job prints 5000 lines and ends
      Then the screen shows "job 1 ended (exit code 0)"

  Rule: the report of a job waits for its last output while nobody can add to it

    Example: the copying is slow
      Given job 1 is running
      When job 1 prints "the filter is blocked" and ends, and only a second later the copying of its output goes on
      Then the report holds the output "the filter is blocked"

  Rule: the output of a job reaches its file also when its copying is asked to end

    Example: everything is asked to end
      Given job 1 is running
      When the copying of job 1's output is asked to end, and after that the job prints "told to end" and ends
      Then the report holds exactly these lines of output, and so does its file:
        | line        |
        | told to end |
