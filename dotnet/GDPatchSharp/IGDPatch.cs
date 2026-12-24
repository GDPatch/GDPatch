// ReSharper disable InconsistentNaming

namespace GDPatchSharp;

public interface IGDPatch {
    List<ModInfo> GetMods();
    string GetRootDirectory();
    string? GetModDirectory(string? modId);

    T? GetConfigOption<T>(string? modId, string section, string option);
    void SetConfigOption<T>(string? modId, string section, string option, T? value);
}
