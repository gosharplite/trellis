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
