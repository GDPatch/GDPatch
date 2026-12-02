// Run in an empty directory with the built loader and no game or mods.
#include <assert.h>
#include <dlfcn.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/stat.h>
#include <unistd.h>

extern int open_nocancel(const char *, int, ...) __asm__("_open$NOCANCEL");

static void check_mode(const char *path, mode_t expected) {
    struct stat st;
    assert(stat(path, &st) == 0);
    mode_t actual = st.st_mode & 07777;
    if (actual != expected) {
        fprintf(stderr, "%s: expected %04o, got %04o\n", path, (unsigned)expected, (unsigned)actual);
        exit(EXIT_FAILURE);
    }
}

static void create_file(const char *path, int mode, mode_t expected) {
    int fd = open_nocancel(path, O_CREAT | O_EXCL | O_WRONLY, mode);
    assert(fd >= 0);
    assert(close(fd) == 0);
    check_mode(path, expected);
}

int main(void) {
    // RTLD_NOLOAD makes a skipped loader a test failure rather than a libc-only pass.
    const char *loader = getenv("DYLD_INSERT_LIBRARIES");
    assert(loader && dlopen(loader, RTLD_NOLOAD | RTLD_LAZY));

    umask(0022);
    FILE *save = fopen("new-run.save", "wx");
    assert(save && fputc('x', save) != EOF && fclose(save) == 0);
    check_mode("new-run.save", 0644);
    create_file("private", 0600, 0600);
    create_file("restricted", 0000, 0000);

    umask(0027);
    create_file("group", 0666, 0640);
    int fd = open_nocancel("new-run.save", O_RDONLY);
    char c;
    assert(fd >= 0 && read(fd, &c, 1) == 1 && c == 'x');
    assert(close(fd) == 0);

    fd = open_nocancel("private", O_CREAT | O_WRONLY, 0777);
    assert(fd >= 0 && close(fd) == 0);
    check_mode("private", 0600);
    return 0;
}
