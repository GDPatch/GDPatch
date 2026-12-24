namespace GDPatchSharp.Loader;

/// <summary>
/// <see cref="GDPatch"/> but scoped per-mod.
/// </summary>
internal class ScopedGDPatch(GDPatch gdpatch, ModInfo modInfo) : IGDPatch {
    public List<ModInfo> GetMods() => gdpatch.GetMods();
    public string GetRootDirectory() => gdpatch.GetRootDirectory();
    public string? GetModDirectory(string? modId) => gdpatch.GetModDirectory(modId ?? modInfo.Id);

    public T? GetConfigOption<T>(string? modId, string section, string option) =>
        gdpatch.GetConfigOption<T>(modId ?? modInfo.Id, section, option);

    public void SetConfigOption<T>(string? modId, string section, string option, T? value)
        => gdpatch.SetConfigOption<T>(modId ?? modInfo.Id, section, option, value);
}
