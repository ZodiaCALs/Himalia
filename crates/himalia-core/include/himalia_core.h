#ifndef HIMALIA_CORE_H
#define HIMALIA_CORE_H

#ifdef __cplusplus
extern "C" {
#endif

char *himalia_version(void);
char *himalia_presets_json(void);
char *himalia_default_settings_json(void);
char *himalia_validate_settings_json(const char *input_json);
char *himalia_smoke_summary_json(void);
void himalia_free_string(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* HIMALIA_CORE_H */
