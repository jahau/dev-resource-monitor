# Platform limitations

| | Windows 10 and 11 | Linux |
|---|---|---|
| CPU, memory, swap | Yes | Yes |
| Own processes | All details | All details |
| Processes of the system and other users | CPU, memory and program file only if Windows allows it; otherwise "–" | CPU and memory, no program file or working directory |
| Containers | One virtual machine | Each process |
| GPU | Depends on the driver | Depends on the driver |
| Notifications | Yes | Needs a notification service, which desktops have |

## Without administrator rights

The application never asks for more rights. If the system does not reveal the program file of a process, the process is marked
"limited details" and recognised by the name that the system reports. The number of such processes is at the bottom of the
window. Common effects:

- A database that runs as a system service is recognised, but its processes are marked.
- Node.js that runs as another user has no project.

On Windows the use of some system processes is not known at all. They show "–" and are missing from the sum of their workload.

Some Linux systems hide the processes of other users completely (`hidepid`). They are then missing from the list, but the
values of the whole computer still include them.

## Memory

A process shows the memory that it has in RAM: the resident set on Linux and the working set on Windows. Memory that several
processes share, such as libraries or the shared buffers of PostgreSQL, is counted for each of them. The sum of the workloads
can therefore be larger than the use of the whole computer. Compare a workload with its own history rather than
with the total.

## Containers

On Linux, containers are ordinary processes, and the ones with a known program are assigned by it. With Docker Desktop, and with WSL
on Windows, containers run in a virtual machine. The computer only sees the machine, so it is one workload in the
category Docker. The application does not talk to the Docker service, because access to it equals administrator rights.

## GPU

GPU readings are optional. If they are missing, the application says why and everything else works. They cover the whole
computer. Several cards are counted, but only the first one is shown in detail.

| | Load | Memory in use |
|---|---|---|
| NVIDIA on Linux, with its own driver | Yes | Yes |
| AMD on Linux (`amdgpu`) | Yes | Yes |
| Others on Linux, such as Intel | Usually not | Usually not |
| Windows | Yes, if Windows has GPU counters | No |

Windows tells an application only how much graphics memory the application itself uses, so that value is left out.

## Standby

There are no samples while the computer sleeps. Charts show a gap, and the waiting times of alerts start over.

## Not supported

macOS, ARM processors and 32-bit systems are not built or tested.
