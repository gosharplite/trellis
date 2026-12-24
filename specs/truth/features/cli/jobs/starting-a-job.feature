Feature: Starting a job

  Rule: the agent gets the job's number at once, while the job runs

    Example: a job that runs long
      Given a turn is running for the prompt "check the pump"
      When the agent puts a long command in the background
      Then the agent gets the number 1 within 1 second, while the job is still running

  Rule: the start of a job is shown

    Example: the first job
      Given a turn is running for the prompt "check the pump"
      When the agent puts a long command in the background
      Then the screen shows "job 1 started"

  Rule: a job runs in the folder and with the environment of its caller

    Example: a prepared shed
      Given a turn is running for the prompt "check the shed"
      When the agent, in the folder "shed" with "TOOL" set to "rake", puts a command in the background that prints both
      Then the output of job 1 names the folder "shed" and "rake"

  Rule: a command that cannot be started is refused

    Example: a misspelled program
      Given a turn is running for the prompt "check the pump"
      When the agent puts a program that does not exist in the background
      Then the command is refused with a line that names "no-such-program"
      And no job has been started

    Example: a misspelled program without arguments
      Given a turn is running for the prompt "check the pump"
      When the agent puts a program that does not exist in the background, without arguments
      Then the command is refused with a line that names "no-such-program"
      And no job has been started

  Rule: a job without a running trellis is refused

    Example: an ordinary shell
      Given no trellis can be reached
      When somebody puts a command in the background with trellis
      Then the command is refused with a line that names "no trellis"
      And the command has not run

  Rule: the background command is answered also when the terminal does not read

    Example: a terminal that reads nothing
      Given a turn is running whose progress the terminal does not read
      When the agent puts a long command in the background
      Then the agent gets the number 1 within 1 second, while the job is still running

  Rule: a job can be started also after the program was replaced

    Example: a new version is installed while the conversation is open
      Given the file of the program was replaced by a new one while the conversation is open
      When the agent puts a long command in the background
      Then the agent gets the number 1 within 1 second, while the job is still running
