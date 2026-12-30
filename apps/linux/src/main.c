#include <stdio.h>
#include <string.h>
#include "himalia_core.h"

int main(int argc, char **argv) {
    char *summary = himalia_smoke_summary_json();
    if (argc > 1 && strcmp(argv[1], "--self-test") == 0) {
        printf("%s\n", summary ? summary : "{\"error\":\"null\"}");
        himalia_free_string(summary);
        return 0;
    }
    char *version = himalia_version();
    printf("Himalia Linux Host v%s\nCore: %s\n", version ? version : "?", summary ? summary : "{}");
    himalia_free_string(version);
    himalia_free_string(summary);
    return 0;
}
