using System.Text.Json;
using System.Text.Json.Serialization;

namespace GDPatchSharp.Loader;

internal class GDPatchIpc {
    private static readonly JsonSerializerOptions SerializerOptions = new() {
        PropertyNamingPolicy = JsonNamingPolicy.SnakeCaseLower,
        Converters = { new JsonStringEnumConverter<ModConfigOptionType>() }
    };

    public T SendCommandWithResponse<T>(IpcCommand command) where T : IpcResponse {
        var response = this.SendCommand(JsonSerializer.Serialize(command, SerializerOptions));

        if (response is null) throw new Exception("Command did not have a matching response");
        var respObj = JsonSerializer.Deserialize<T>(response, SerializerOptions);
        return respObj ?? throw new Exception("Failed to deserialize response");
    }

    public void SendCommand(IpcCommand command) {
        this.SendCommand(JsonSerializer.Serialize(command, SerializerOptions));
    }

    private unsafe string? SendCommand(string str) {
        var command = GDPatchDotnetString.Create(str.Trim());
        try {
            var response = Entrypoint.Interface!.Value.ProcessIpc(command);
            try {
                return response == null ? null : response->ToString();
            } finally {
                if (response != null) response->Free();
            }
        } finally {
            command->Free();
        }
    }

    [JsonPolymorphic(TypeDiscriminatorPropertyName = "type")]
    [JsonDerivedType(typeof(GetModListIpcCommand), typeDiscriminator: "GetModList")]
    [JsonDerivedType(typeof(GetRootDirectoryIpcCommand), typeDiscriminator: "GetRootDirectory")]
    [JsonDerivedType(typeof(GetModDirectoryIpcCommand), typeDiscriminator: "GetModDirectory")]
    [JsonDerivedType(typeof(GetConfigOptionIpcCommand), typeDiscriminator: "GetConfigOption")]
    [JsonDerivedType(typeof(SetConfigOptionIpcCommand), typeDiscriminator: "SetConfigOption")]
    public record IpcCommand;

    public record GetModListIpcCommand : IpcCommand;
    public record GetRootDirectoryIpcCommand : IpcCommand;

    public record GetModDirectoryIpcCommand : IpcCommand {
        public string ModId { get; set; } = null!;
    }

    public record GetConfigOptionIpcCommand : IpcCommand {
        public string ModId { get; set; } = null!;
        public string Section { get; set; } = null!;
        public string Option { get; set; } = null!;
    }

    public record SetConfigOptionIpcCommand : IpcCommand {
        public string ModId { get; set; } = null!;
        public string Section { get; set; } = null!;
        public string Option { get; set; } = null!;
        public object? Value { get; set; }
    }

    [JsonPolymorphic(TypeDiscriminatorPropertyName = "type")]
    [JsonDerivedType(typeof(ModListIpcResponse), typeDiscriminator: "ModList")]
    [JsonDerivedType(typeof(RootDirectoryIpcResponse), typeDiscriminator: "RootDirectory")]
    [JsonDerivedType(typeof(ModDirectoryIpcResponse), typeDiscriminator: "ModDirectory")]
    [JsonDerivedType(typeof(ConfigOptionIpcResponse<>), typeDiscriminator: "ConfigOption")]
    public record IpcResponse;

    public record ModListIpcResponse : IpcResponse {
        public List<ModInfo> Value { get; set; } = [];
    }

    public record RootDirectoryIpcResponse : IpcResponse {
        public string Value { get; set; } = null!;
    }

    public record ModDirectoryIpcResponse : IpcResponse {
        public string? Value { get; set; }
    }

    public record ConfigOptionIpcResponse<T> : IpcResponse {
        public T? Value { get; set; }
    }
}
