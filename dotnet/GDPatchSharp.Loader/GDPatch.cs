namespace GDPatchSharp.Loader;

internal class GDPatch : IDisposable {
    internal readonly GDPatchIpc Ipc;
    private readonly List<ModInfo> mods;
    private readonly string rootDirectory;

    public GDPatch() {
        this.Ipc = new GDPatchIpc();

        this.mods = this.Ipc
                        .SendCommandWithResponse<GDPatchIpc.ModListIpcResponse>(
                             new GDPatchIpc.GetModListIpcCommand())
                        .Value;
        this.rootDirectory = this
                            .Ipc.SendCommandWithResponse<GDPatchIpc.RootDirectoryIpcResponse>(
                                 new GDPatchIpc.GetRootDirectoryIpcCommand())
                            .Value;
    }

    public List<ModInfo> GetMods() => [.. this.mods];

    public string GetRootDirectory() => this.rootDirectory;

    public string? GetModDirectory(string modId)
        => this.Ipc.SendCommandWithResponse<GDPatchIpc.ModDirectoryIpcResponse>(
            new GDPatchIpc.GetModDirectoryIpcCommand {
                ModId = modId
            }).Value;

    public T? GetConfigOption<T>(string modId, string section, string option)
        => this.Ipc.SendCommandWithResponse<GDPatchIpc.ConfigOptionIpcResponse<T>>(
            new GDPatchIpc.GetConfigOptionIpcCommand {
                ModId = modId,
                Section = section,
                Option = option
            }).Value;

    public void SetConfigOption<T>(string modId, string section, string option, T? value)
        => this.Ipc.SendCommand(
            new GDPatchIpc.SetConfigOptionIpcCommand {
                ModId = modId,
                Section = section,
                Option = option,
                Value = value
            });

    public void Dispose() {
        this.Ipc.Dispose();
    }
}
