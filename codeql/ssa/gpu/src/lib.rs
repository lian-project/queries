//! CodeQL's C/C++ dataflow SSA core (`datalog_codeql_ssa`) on the GPU pipeline of the CodeQL
//! Stage 1 port (`codeql-stage1-gpu`), with the long recursions unrolled.
#![recursion_limit = "4096"]
#![allow(non_snake_case, unused_variables)]

pub mod engine {
    // A GPU round has a fixed cost, so the recursive relations below take fewer, longer rounds.
    // The first five are replaced by their rules inside their loops and are no longer recursive.
    // Each later name doubles the steps its loop takes per round: 2 for LiveExit, PhiKey and GW,
    // 4 for ReachesEnd and RRE, 8 for SDRR and Up. The answers do not depend on this list.
    // SRDatalog's `views::strides` chose it from one profile of FFmpeg on an RTX 6000 Ada.
    // Keep PhiKey while DefBlock and InDefDF are listed: at one step per round the engine tries
    // its bit-vector closure on that loop, which is far slower on wide inputs.
    datalog_codeql_ssa::ssa_engine!(evaluate, pipeline {
        surface = [::cq_datalog::passes::surface_if_let, ::cq_datalog::passes::unfold(
            LiveEntry, DefBlock, InDefDF, InReadDF, FIP,
            LiveExit, PhiKey, SDRR, SDRR, SDRR, ReachesEnd, ReachesEnd, RRE, RRE, Up, Up, Up, GW
        )];
        seminaive = ::cq_datalog::passes::seminaive(driver(delta_first););
        storage_rewrites = [::cq_datalog_canonical::canonical(ordered), ::cq_gpu_datalog::device_storage];
        cq = pipeline {
            physical = [::cq_gpu_sequence::capture_constants];
            structures = [::cq_gpu_datalog::bind_inputs, ::cq_gpu_sequence::bind_runs, ::cq_gpu_sequence::select_catalog];
            sequence = ::mini_linq::passes::sequence;
            decompose = [::cq_gpu_sequence::decompose, ::cq_gpu_sequence::output(reserve_previous), ::cq_gpu_sequence::roots(spread)];
            stage = ::cq_gpu_sequence::stage;
            grade = ::cq_gpu_sequence::machine_grade;
            print = ::cq_gpu_sequence::translate_arena;
        };
        terminals = [::cq_gpu_sequence::translate_arena => batch];
        round = [::cq_gpu_datalog::bind_round(binding = 5, head_cursor)];
        print = ::cq_gpu_datalog::print_rounds;
    });
}
