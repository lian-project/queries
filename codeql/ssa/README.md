# C/C++ SSA and DataFlowIntegration

[All queries](../../catalog/README.md) · [Run and validate](../README.md) · [Input schema](src/lib.rs) · [Complete program](src/program.rs)

The program computes **47 result sets together**. Follow a rule to its first clause or an export to see how the output columns are ordered.

| Export | Arity | Rule |
| --- | ---: | --- |
| [`out_varRef`](src/program.rs#L348) | 4 | [`VarRef`](src/program.rs#L162) |
| [`out_lvMaxRank`](src/program.rs#L349) | 3 | [`LvMax`](src/program.rs#L167) |
| [`out_firstRoCW`](src/program.rs#L350) | 3 | [`Fr`](src/program.rs#L172) |
| [`out_liveAtEntry`](src/program.rs#L351) | 2 | [`LiveEntry`](src/program.rs#L175) |
| [`out_liveAtExit`](src/program.rs#L352) | 2 | [`LiveExit`](src/program.rs#L177) |
| [`out_liveAtRank`](src/program.rs#L353) | 3 | [`LAR`](src/program.rs#L180) |
| [`out_liveAfterWrite`](src/program.rs#L354) | 3 | [`LAW`](src/program.rs#L184) |
| [`out_inDefDF`](src/program.rs#L355) | 2 | [`InDefDF`](src/program.rs#L192) |
| [`out_writeKey`](src/program.rs#L356) | 3 | [`WriteKey`](src/program.rs#L188) |
| [`out_phiKey`](src/program.rs#L357) | 2 | [`PhiKey`](src/program.rs#L193) |
| [`out_defAt`](src/program.rs#L358) | 4 | [`DefAt`](src/program.rs#L195) |
| [`out_uncertainDef`](src/program.rs#L359) | 1 | [`UncertainDef`](src/program.rs#L200) |
| [`out_sdRef`](src/program.rs#L360) | 4 | [`SdRef`](src/program.rs#L203) |
| [`out_sdMaxRank`](src/program.rs#L361) | 3 | [`SdMax`](src/program.rs#L206) |
| [`out_sdReachesRank`](src/program.rs#L362) | 4 | [`SDRR`](src/program.rs#L208) |
| [`out_sdLiveThrough`](src/program.rs#L363) | 3 | [`SdLT`](src/program.rs#L211) |
| [`out_reachesEnd`](src/program.rs#L364) | 3 | [`ReachesEnd`](src/program.rs#L213) |
| [`out_reachesReadWithin`](src/program.rs#L365) | 4 | [`Within`](src/program.rs#L216) |
| [`out_sdReachesRead`](src/program.rs#L366) | 4 | [`SdRead`](src/program.rs#L219) |
| [`out_ssaDefReachesRead`](src/program.rs#L367) | 4 | [`SsaRead`](src/program.rs#L223) |
| [`out_phiHasInput`](src/program.rs#L368) | 3 | [`PhiHasInput`](src/program.rs#L225) |
| [`out_inReadDF`](src/program.rs#L369) | 2 | [`InReadDF`](src/program.rs#L231) |
| [`out_synthPhiRead`](src/program.rs#L370) | 2 | [`SynthPhiRead`](src/program.rs#L233) |
| [`out_phiReadKey`](src/program.rs#L372) | 2 | [`SynthPhiRead`](src/program.rs#L233) |
| [`out_defExtAt`](src/program.rs#L373) | 4 | [`DefExtAt`](src/program.rs#L235) |
| [`out_adRef`](src/program.rs#L374) | 4 | [`AdRef`](src/program.rs#L239) |
| [`out_adMaxRank`](src/program.rs#L375) | 3 | [`AdMax`](src/program.rs#L244) |
| [`out_adLiveThrough`](src/program.rs#L376) | 3 | [`AdLT`](src/program.rs#L246) |
| [`out_refReachesEnd`](src/program.rs#L377) | 4 | [`RRE`](src/program.rs#L248) |
| [`out_adjRefRead`](src/program.rs#L378) | 5 | [`AdjRead`](src/program.rs#L251) |
| [`out_adjRefPhi`](src/program.rs#L379) | 5 | [`AdjPhi`](src/program.rs#L254) |
| [`out_getAPhiInputDef`](src/program.rs#L380) | 3 | [`GAPID`](src/program.rs#L263) |
| [`out_relevantBackEdge`](src/program.rs#L381) | 2 | [`RBE`](src/program.rs#L271) |
| [`out_phiInputHasRead`](src/program.rs#L382) | 2 | [`PIHR`](src/program.rs#L276) |
| [`out_guardBranchTarget`](src/program.rs#L383) | 1 | [`GCBT`](src/program.rs#L278) |
| [`out_phiInputGuardEquiv`](src/program.rs#L384) | 2 | [`PIGE`](src/program.rs#L285) |
| [`out_relevantPhiInput`](src/program.rs#L385) | 2 | [`RPI`](src/program.rs#L287) |
| [`out_phiStepsToPhiInput`](src/program.rs#L386) | 4 | [`PSPI`](src/program.rs#L291) |
| [`out_phiStepsToRef`](src/program.rs#L387) | 4 | [`PSTR`](src/program.rs#L295) |
| [`out_phiUniq`](src/program.rs#L388) | 1 | [`Uniq`](src/program.rs#L317) |
| [`out_exprNodeKey`](src/program.rs#L389) | 2 | [`ExprKey`](src/program.rs#L322) |
| [`out_defNodeKey`](src/program.rs#L390) | 1 | [`DefNodeKey`](src/program.rs#L324) |
| [`out_inputNodeKey`](src/program.rs#L391) | 2 | [`InputKey`](src/program.rs#L325) |
| [`out_flowOutOf`](src/program.rs#L392) | 5 | [`FOO`](src/program.rs#L333) |
| [`out_flowFromRefToNode`](src/program.rs#L393) | 4 | [`FFR`](src/program.rs#L336) |
| [`out_flowIntoPhi`](src/program.rs#L394) | 4 | [`FIP`](src/program.rs#L341) |
| [`out_localFlowStep`](src/program.rs#L395) | 4 | [`LFS`](src/program.rs#L344) |
