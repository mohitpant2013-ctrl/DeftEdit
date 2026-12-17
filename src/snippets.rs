pub fn keywords(language: &str) -> &'static str {
    match language {
        "Python" => "False None True and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield match case",
        "Java" => "abstract assert boolean break byte case catch char class const continue default do double else enum extends final finally float for goto if implements import instanceof int interface long native new package private protected public return short static strictfp super switch synchronized this throw throws transient try void volatile while true false null _ exports module non-sealed open opens permits provides record requires sealed to transitive uses var with yield",
        "C" => "auto break case char const continue default do double else enum extern float for goto if inline int long register restrict return short signed sizeof static struct switch typedef union unsigned void volatile while _Alignas _Alignof _Atomic _Bool _Complex _Generic _Imaginary _Noreturn _Static_assert _Thread_local",
        "Rust" => "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return Self self static struct super trait true type unsafe use where while abstract become box do final macro override priv typeof unsized virtual yield",
        "Shell" => "if then else elif fi case esac for while until do done in function select time coproc break continue return exit export readonly local declare typeset unset shift source eval exec set trap wait read printf echo test true false alias unalias cd pwd getopts hash help history jobs kill logout mapfile popd pushd shopt suspend umask caller command compgen complete compopt dirs disown enable fc fg let readarray type ulimit builtin dot times",
        _ => "",
    }
}

pub fn snippet(language: &str, name: &str) -> Option<&'static str> {
    match (language, name) {
        ("Python","function") => Some("def function_name(arg):\n    \"\"\"Describe the function.\"\"\"\n    return arg\n"),
        ("Python","class") => Some("class ClassName:\n    def __init__(self, value):\n        self.value = value\n"),
        ("Python","main") => Some("def main():\n    pass\n\nif __name__ == \"__main__\":\n    main()\n"),
        ("Python","try") => Some("try:\n    pass\nexcept Exception as exc:\n    print(exc)\n"),
        ("Python","loop") => Some("for item in items:\n    print(item)\n"),
        ("Java","class") => Some("public class ClassName {\n    public static void main(String[] args) {\n        \n    }\n}\n"),
        ("Java","method") => Some("public static void methodName() {\n    \n}\n"),
        ("Java","try") => Some("try {\n    \n} catch (Exception ex) {\n    ex.printStackTrace();\n}\n"),
        ("Java","loop") => Some("for (int i = 0; i < limit; i++) {\n    \n}\n"),
        ("Java","interface") => Some("public interface InterfaceName {\n    void execute();\n}\n"),
        ("C","main") => Some("#include <stdio.h>\n\nint main(void) {\n    printf(\"Hello, world!\\n\");\n    return 0;\n}\n"),
        ("C","function") => Some("int function_name(int value) {\n    return value;\n}\n"),
        ("C","struct") => Some("typedef struct {\n    int id;\n} Item;\n"),
        ("C","loop") => Some("for (int i = 0; i < limit; ++i) {\n    \n}\n"),
        ("C","header") => Some("#ifndef HEADER_H\n#define HEADER_H\n\n\n#endif /* HEADER_H */\n"),
        ("Rust","main") => Some("fn main() {\n    println!(\"Hello, world!\");\n}\n"),
        ("Rust","function") => Some("fn function_name(value: i32) -> i32 {\n    value\n}\n"),
        ("Rust","struct") => Some("#[derive(Debug, Clone)]\nstruct Item {\n    value: i32,\n}\n"),
        ("Rust","enum") => Some("enum State {\n    Ready,\n    Running,\n    Finished,\n}\n"),
        ("Rust","result") => Some("fn run() -> Result<(), Box<dyn std::error::Error>> {\n    Ok(())\n}\n"),
        ("Shell","script") => Some("#!/usr/bin/env bash\nset -euo pipefail\n\nmain() {\n    echo \"Hello, world!\"\n}\n\nmain \"$@\"\n"),
        ("Shell","function") => Some("function_name() {\n    local value=\"$1\"\n    printf '%s\\n' \"$value\"\n}\n"),
        ("Shell","if") => Some("if [[ -n \"$value\" ]]; then\n    echo \"set\"\nelse\n    echo \"empty\"\nfi\n"),
        ("Shell","loop") => Some("for item in \"$@\"; do\n    printf '%s\\n' \"$item\"\ndone\n"),
        ("Shell","case") => Some("case \"$value\" in\n    start) echo \"Starting\" ;;\n    stop) echo \"Stopping\" ;;\n    *) echo \"Unknown option\" ;;\nesac\n"),
        _ => None,
    }
}
