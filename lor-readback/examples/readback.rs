//! 输出选择性复原的数据，用于对比提取自两份 PE 的静态记录。
//! 只使用内存常量，不接受参数或外部路径。
use lor_recovered::{catalog::*, events::EVENT_SHAPES, records::*};

fn main() {
    println!(
        "D\t{}\t{}\t{}",
        HOST_ROOT_LITERAL,
        EXTRA_GUEST_ROOT_LITERALS.join("\t"),
        WORKSPACE_TARGET
    );
    for p in mount_policies() {
        println!("P\t{}\t{}\t{}", p.id, p.description, p.origin);
        for &Checkpoint(a, b, c, d) in p.checkpoints {
            println!("C\t{a}\t{b}\t{c}\t{d}");
        }
        for r in p.refusals {
            println!("R\t{}\t{}", r.rule(), r.cli_exit_code());
        }
    }
    println!("M\t{}", MOUNT_FIELDS.join("\t"));
    println!("S\t{}", SANDBOX_META_FIELDS.join("\t"));
    for event in EVENT_SHAPES {
        println!(
            "E\t{}\t{}\t{}",
            event.variant,
            event.wire_name,
            event.fields.join(",")
        );
    }
    let limits = OBSERVED_LIMITS;
    println!(
        "B\t{}\t{}\t{}",
        limits.extra_mounts, limits.list_bytes, limits.kernel_command_line_bytes
    );
}
