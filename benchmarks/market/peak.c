// Keep the Python interpreter's high-water mark out of the child's peak RSS.
#include <spawn.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>

extern char **environ;

int main(int argc, char **argv) {
    pid_t pid;
    int status;
    struct rusage usage;
    if (argc < 2 || posix_spawnp(&pid, argv[1], NULL, NULL, &argv[1], environ) ||
        wait4(pid, &status, 0, &usage) < 0 || status != 0) return 1;
    fprintf(stderr, "%ld\n", usage.ru_maxrss);
    return 0;
}
