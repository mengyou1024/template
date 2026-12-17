// 为单实例应用生成一个唯一的实例 ID。
// nsh 的 Windows / Linux 后端用 AppOptions.app_id(反向域名)标识单实例应用，
// 这里生成的 UUID 拼进 app_id，保证从模板生成的每个项目互不冲突。
let os_arch = variable::get("os-arch");

let uuid = if os_arch.starts_with("windows-") {
    system::command(
        "powershell",
        ["-NoProfile", "-Command", "[System.Guid]::NewGuid().ToString()"],
    )
} else if os_arch.starts_with("linux-") {
    system::command("cat", ["/proc/sys/kernel/random/uuid"])
} else {
    system::command("uuidgen")
};

variable::set("app_instance_id", uuid.to_lower());
