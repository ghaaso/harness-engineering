# P22, grid cells: account of five texts (step 2 of the kit's final-design round, 2026-12-10)

In the field's own terms only. Nothing is carried over to software or to the kit. The field's existing account is
`research-tree/build/units/kit-redo/FIELD-TREE-grid-cells.md` (GC-A to GC-F, the round-2 table G1-G15); its section 3
lists all five texts below as unread. Where an entry here meets a mechanism of that account, it names it.

Plain copies: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\grid-cells\<key>\text.txt`
(all five exist; none was made here). Line numbers below are of those copies.

**A note on symbols (X-152 only).** The plain copy of Burak and Fiete loses the PDF's symbol font: `~` stands for =,
`{` for minus, `z` for plus, `!` for "proportional to", `D` for Delta, `l` for lambda, `a` for alpha, `h` for theta,
`S...T` for angle brackets, `p` for pi, `,` before a number for "about". Laws below are quoted as the copy shows them,
with the reading in square brackets. The reading is a transcription of the font, not a change of content.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-152 | burak-fiete-2009 | 1005 | 1-1005 (references 913-1005 seen, not written) | 20 (P22-1 to P22-20) |
| X-153 | moser-2015 | 958 | 1-958 (references 342-958 seen, not written) | 15 (P22-21 to P22-35) |
| X-154 | moser-moser-2014-network-mechanisms-of-grid-cells | 504 | 1-504 (references 248-504 seen, not written) | 10 (P22-36 to P22-45) |
| X-155 | rns-rome-lecture6-2023 | 680 | 1-680 (formulas on slides 29-33 not legible in the copy) | 11 (P22-46 to P22-56) |
| X-157 | touretzky-cmu15883-hc-gridcells | 443 | 1-443 (figure-only slides have titles only) | 9 (P22-57 to P22-65) |

---

# X-152. Burak and Fiete 2009, "Accurate path integration in continuous attractor network models of grid cells"

A modelling paper: rate and spiking simulations of one grid network (one period) driven by velocity input; no
recording except a reanalysis of published spike trains (Figure S4, S5). It concerns one module; it does not treat
several periods or a read-out across modules (that is GC-A to GC-F of the existing account).

## P22-1. Pattern formation by surround inhibition: a lattice of activity blobs (X-152 burak-fiete-2009)
- What it is: each neuron inhibits a surrounding ring of local neurons and the whole sheet gets broad excitatory
  feedforward drive; if inhibition is strong enough the uniform state destabilises ("Turing instability") and the
  population forms "a regular pattern of discrete blobs of neural activity, arranged on the vertices of a regular
  triangular lattice". All translations (phases) of the pattern are equivalent steady states, so they form "a
  continuous attractor manifold".
- Law: weight matrix (eq. 2) `Wij~W0 xi{xj {l^ehj` [W_ij = W0(x_i - x_j - l e_theta_j)]; (eq. 3) `W0(x)~a e{cjxj2
  {e{bjxj2` [W0(x) = a e^(-gamma|x|^2) - e^(-beta|x|^2)]. "The pattern period depends on the width of the inhibitory
  surround", parameterised by beta^(-1/2) (Figure 1 caption, lines 148-152).
- Sizes: a = 1, gamma = 1.05 x beta, beta = 3/lambda_net^2, lambda_net = 13 neurons "approximately the periodicity of
  the formed lattice in the neural sheet" (lines 728-732). With a = 1 "all connectivity is inhibitory; thus, local
  surround inhibition alone is sufficient"; a > 1 (excitation) does not change results qualitatively (lines 732-736).
- Conditions: inhibitory interactions "sufficiently strong" (line 88); if recurrent weights are too weak "pattern
  formation ... does not occur at all. The uniform mode ... becomes stable" (lines 252-255).
- Cannot do: the population pattern alone gives no single-neuron grid; that needs P22-2.
- Depends on: none.
- Place: Results first paragraphs and Figure 1, lines 85-94, 148-162; Methods lines 714-736.

## P22-2. Velocity coupling: shifted outgoing weights plus head-direction input make the pattern flow (X-152)
- What it is: each neuron carries a direction label theta; its outgoing centre-surround profile is shifted a few
  neurons along theta, and it gets input from a speed-modulated head-direction cell tuned to theta. With equal inputs
  the opposing shifts balance and the pattern is static; when the rat moves, the cells labelled with that direction
  get more input and "drive a flow of the network pattern along their preferred direction". Flow of the population
  pattern past a fixed neuron gives that neuron a spatially periodic response (Figure 1C).
- Law: feedforward input (eq. 4) `Bi~A(xi)(1za^ehi :v)` [B_i = A(x_i)(1 + alpha e_theta_i . v)], v the rat's velocity
  in m/s. "The magnitudes of both l and a multiplicatively determine how strongly velocity inputs drive the pattern".
  "If a|v|<<1, we can expect the velocity inputs to drive pattern flow without destroying the stability of the formed
  lattice" (lines 748-757). The single-neuron grid spacing is set by (i) the population period (shape of W0) and (ii)
  the gain of flow per velocity, which depends on l and alpha (lines 758-762).
- Sizes: l fixed so outgoing weights are shifted 2 neurons; alpha = 0.10315 (lines 753-758). Preferred directions
  restricted to N, S, E, W; each 2x2 block of the sheet holds one neuron of each direction (lines 781-795).
- Conditions: "The triangular lattice pattern is only stable for small values of the shift l" (line 753). The
  velocity inputs must also be scaled by the envelope A "to insure the same flow rate in the faded regions as in the
  bulk", because local flow rate = velocity-modulated part of the input / total input (lines 766-772).
- Cannot do: in the rat the directions "might span the continuum (0,2pi)"; the model uses four (lines 787-791).
- Depends on: P22-1.
- Place: Results lines 96-123; Figure 1B; Methods lines 738-772.

## P22-3. Three equivalent tests of accurate integration (X-152)
- What it is: if the internal estimate drifts by half a grid period the neuron fires between vertices and the
  single-neuron (SN) response blurs "until no grid would be discernible", even if the population pattern stays
  perfectly periodic. Hence equivalent: (1) coherent SN grids; (2) path integration over the whole trajectory with
  errors smaller than the grid period; (3) "Linear relationship between network flow velocity and input velocity over
  the input velocity range, independent of direction".
- Law: the equivalence as stated (lines 212-215, 181-186). Decoherence criterion used later: drift of half the pattern
  period (lines 379-381).
- Sizes: none beyond "half a grid period".
- Conditions: apply to both periodic and aperiodic networks (lines 187-189).
- Cannot do: a regular-looking pattern near the edges "is necessary, but not sufficient, for accurate integration"
  (lines 223-225).
- Depends on: P22-2.
- Place: "Equivalent Conditions for Accurate Path Integration", lines 200-215, 181-189.

## P22-4. A periodic (torus) network integrates accurately (X-152)
- What it is: neurons near each edge connect to the opposite edge (torus). Driven by a recorded rat trajectory, the
  pattern phase tracks the true position and the SN response is a coherent grid.
- Law: none stated beyond the measured error.
- Sizes: 128^2 (about 10^4) neurons in a square sheet (line 135). Trajectory about 20 minutes, about 260 m, in a 2 m
  circular enclosure; total error about 15 cm against a grid period of about 48 cm; "less than 0.1 cm per meter
  traveled and less than 0.01 cm per second"; rat speeds 0-1 m/s (lines 183-194, 167-168). A deterministic periodic
  network of 40^2 (about 10^3) neurons also gives coherent SN grids over the same trajectory (lines 196-198, Figure
  S1 lines 814-831). Envelope A = 1 everywhere (lines 774-775).
- Conditions: deterministic (rate) dynamics. For the torus, "parameters for the aperiodic network have to be chosen
  to be commensurate with the size of the network to avoid excess strain and the formation of defects when the
  boundaries are made periodic" (lines 837-842).
- Cannot do: "It is unclear whether a torus-like network topology ... exists in the rat's brain" (lines 194-196).
- Depends on: P22-1, P22-2.
- Place: "A Periodic Network Accurately Integrates Rat Velocity", lines 131-198; Figure 2A-C.

## P22-5. Aperiodic sheet: taper the feedforward input, not the weights (X-152)
- What it is: in a sheet with free edges the pattern must re-form at the edges as it flows; new blobs must form at
  the right positions. Abrupt termination of weights and inputs at the edge distorts the pattern there, and edge
  distortions "globally destroy the possibility of generating grid-like SN responses for any neuron, including those
  in the interior". Fading the weights to zero makes the uniform mode stable at the edges (a band of uniformly active
  neurons, Figure S2). Keeping local weights constant and tapering only the feedforward input keeps local patterning
  robust while boundary blobs become weaker and have less influence on the flow.
- Law: "if the network dynamics of Eq. 1 has a particular spatially patterned solution s ... for a given strength of
  input B, the solution for the scaled input vector cB is the same spatial pattern, scaled in amplitude to cs"
  (lines 270-274). Envelope (eq. 5): A(x) = 1 for |x| < R - Delta_r; A(x) = exp[-a0((|x| - R + Delta_r)/Delta_r)^2]
  for R - Delta_r <= |x| <= R (lines 783-788, garbled in the copy; reading of the font).
- Sizes: R = 64 (diameter of the network; 128 in Figure 3 D4), a0 = 4; Delta_r = R in all aperiodic runs except
  Figure 3 A-C, D2, D4 (Delta_r = 32) and D3 (Delta_r = 16) (lines 793-804).
- Conditions: "if the weakening of external inputs is sufficiently gradual (compared to the spacing between activity
  blobs ...)" (lines 274-277). "Even subtle distortions of the pattern near the edges cause similar problems" (lines
  243-244).
- Cannot do: "accurate path integration in aperiodic networks is not as generic an outcome as it was in the periodic
  network ... requires attention to details and tuning" (lines 225-230).
- Depends on: P22-1, P22-2.
- Place: "An Appropriately Configured Aperiodic Network ...", lines 191-288; Figure S2 lines 833-842.

## P22-6. Pinning and rotation at the boundary; size and fade set them (X-152)
- What it is: in the aperiodic network the flow is not proportional to velocity: below a velocity there is no flow
  ("pinned"), and the velocity input, meant to translate, also rotates the pattern. Two factors act independently:
  sharper input fading causes more pinning; a larger network at fixed fade reduces pinning and improves linearity.
  The same factors stabilise orientation.
- Law: "boundary effects scale as the ratio of network periphery to network area" (lines 343-345). "the larger the
  network the better" (lines 254-256).
- Sizes: pinned below about 10 cm/s in Figure 3 D2 (lines 239-241). Fade Delta_r = 64, 32, 16 for D1, D2, D3 at 128
  neurons per side; D4 = 256 per side with D2's fade (lines 296-299). A 128^2 aperiodic network integrates over 260 m
  and 20 minutes with deterministic dynamics; "we were unable to construct an aperiodic network substantially smaller
  than 10^4 neurons which performs comparably well" (lines 264-273).
- Conditions: "a relatively subtle difference in how activity fades near the network boundary is sufficient to cause
  a transition from accurate path integration ... into poor tracking and the complete absence of SN grids" (lines
  248-251). Network size "strongly constrains the accuracy of integration in aperiodic networks, to a greater extent
  than in the periodic case" (lines 271-273).
- Cannot do: "we did not strenuously attempt to optimize all parameters" (lines 267-268).
- Depends on: P22-5, P22-7.
- Place: lines 227-273; Figure 3 (lines 293-300).

## P22-7. The attractor manifold: which deformations last and which decay (X-152)
- What it is: assuming the dynamics minimise an energy, steady states are minima. In the periodic network rigid
  translations have equal energy (a flat trough, the continuous attractor); rotations, stretches, noise or removed
  blobs raise the energy and "quickly (over a few hundred milliseconds or less) decay". Inputs that translate move
  the state along the trough "even if the inputs are small", and the integrated input stays in the phase. In the
  aperiodic network translations are "similar but not exactly equivalent" (a rippled trough): input must exceed the
  ripple, which is why there is pinning; rotations about the centre of a circular sheet are a flat direction, so any
  input coupling to rotation, or noise, rotates the pattern.
- Law: "This assumption is precisely correct in the absence of a velocity-driven shift mechanism, since the
  connectivity matrix is then symmetric" (lines 286-288). "the structure of the attractor manifold ... is completely
  determined by the matrix of pairwise weights between neurons and the inputs received by each neuron" (lines 358-
  361).
- Sizes: decay of off-manifold states "over a few hundred milliseconds or less" (lines 317-318).
- Conditions: ripple small if activity fades smoothly to zero at the boundary (lines 332-337).
- Cannot do: with the shift mechanism the energy picture is an assumption (lines 284-288).
- Depends on: P22-1, P22-5.
- Place: "The Attractor Manifold", lines 275-369; Figure 4 (lines 308-322).

## P22-8. Integration split into a memory and an increment (X-152)
- What it is: "Integration can be decomposed into two elements: a memory that holds onto the state of the
  integrator, and a mechanism that correctly increments the state of the integrator in response to inputs." The
  linearity of the velocity response measures the increment; drift with no velocity input and no corrective cue
  measures the memory.
- Law: the decomposition as quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P22-3 (linearity), P22-9 (drift).
- Place: lines 400-410.

## P22-9. Noise-driven phase drift is diffusive and shrinks with network size (X-152)
- What it is: with stochastic (spiking) neurons the pattern drifts along the manifold with no velocity input; the
  state stays on the manifold (no stretching) and the phase random-walks. The diffusion constant falls with network
  size and rises with the spike-interval variability (CV). Noise "decoheres" the SN response when it drifts the phase
  by half the pattern period, which gives a maximal duration of accurate integration.
- Law: `SDx2T~DtransDt` [<Delta x^2> = D_trans Delta t] (line 368); `Dtrans! (CV)2/N` [D_trans proportional to
  CV^2/N] (lines 371-374); the coherence time "scales like Dt!l2N/CV2" [Delta t proportional to lambda^2 N / CV^2],
  lambda the period of the population pattern (Figure 6 caption, lines 433-435, interleaved in the copy).
- Sizes: about 400 s in a periodic network of 10^4 neurons at CV = 1 (lines 383-385); N D approximately 2500
  neurons^2/s; half the population period taken as 10 pixels (lines 433-435); diffusive fit over 25 s (lines 423-
  425); CVs simulated 1/sqrt 8, 1/sqrt 4, 1/sqrt 2, 1 (line 417); N = 32^2 and 128^2 collapse when D is multiplied by
  N (lines 428-429). "the interval of accurate integration, set by noise-driven drift, decreases linearly with
  decreasing network size" (lines 391-393).
- Conditions: inhomogeneous Poisson (CV = 1) periodic network still gives coherent SN responses over long
  trajectories (lines 382-385). The weak size dependence of the deterministic case "gives way to a stronger
  sensitivity on size in the presence of neural noise" (lines 387-395).
- Cannot do: "neural noise sets limits on the minimum size of the network needed to produce accurate integration,
  even in the periodic network" (lines 393-395).
- Depends on: P22-7, P22-19 (spiking method).
- Place: "Spiking Networks and Noise", lines 371-398; Figure 6 (lines 414-439).

## P22-10. Noise-driven rotation in the aperiodic network is the worse limit (X-152)
- What it is: rotational drift in aperiodic networks is also diffusive; with a limit on rotation before the SN
  pattern is destroyed it gives a time limit shorter than the translational one. In the aperiodic network "rotations
  are the more severe source of noise-driven decoherence".
- Law: `SDh2T~DrotDt` [<Delta theta^2> = D_rot Delta t] (line 446); `Drot!(CV)2` [D_rot proportional to CV^2] (line
  443). Criterion: rotational drift smaller than pi/12 (line 447).
- Sizes: about 85 s at CV = 1 and about 680 s at CV = 1/sqrt 8 (lines 452-457). With Poisson spiking the aperiodic
  network's SN grid is destroyed over a "~130 meter, 10-minute trajectory, in particular due to rotations"; with low
  enough CV it is coherent over 10 minutes and about 130 m (lines 386-398). D_rot measured in a 128x128 aperiodic
  network from 20-minute simulations (lines 436-437).
- Conditions: translational drift of the aperiodic network assumed similar to the periodic one's (lines 458-461).
  The 128^2 aperiodic network "required a smaller CV, compared to the periodic network (where there are no rotations)
  to achieve a similar performance" (lines 463-467).
- Cannot do: none stated beyond the assumption above.
- Depends on: P22-7, P22-9.
- Place: lines 441-467; Figure 6F.

## P22-11. Recorded grid cells fire sub-Poisson (X-152)
- What it is: since sub-Poisson spiking matters for accuracy in the model, published dMEC spike trains were
  reanalysed: grid cell firing "is significantly sub-Poisson" (Figure S4). CV = s(ISI)/m(ISI), estimated in blocks of
  roughly constant rate.
- Law: CV = s(ISI)/m(ISI) (line 879).
- Sizes: method (1) blocks with |v| < v_cutoff = 8 cm/s lasting more than T_v = 4 s, none with displacement over
  lambda/4; method (2) blocks with instantaneous rate above r_high = 10 Hz lasting more than T_r = 5 s; points binned
  in 1 Hz bins (lines 889-911, 873).
- Conditions: "it is not possible to exactly compare the CV used in our simulations and the CV of the recorded cells"
  (lines 478-492): many cell types, unknown network size, correlations not in the model, CV a low-dimensional measure.
- Cannot do: neither method "guarantees that the underlying firing rate within one interval is constant" (lines
  878-881).
- Depends on: P22-9.
- Place: lines 469-498; Figure S4 lines 865-882.

## P22-12. Blurring time scale and upper bounds on integration (X-152)
- What it is: from the model's noise and size, a significant blurring of the SN response is expected within minutes
  to tens of minutes. Even noise-free large networks have finite accuracy. Periodic networks are little affected by
  parameter tuning; aperiodic ones are "upper-bounded in their performance by the corresponding periodic network",
  so the estimates are upper bounds on integration accuracy in dMEC "within the continuous-attractor picture".
- Law: none beyond P22-9 and P22-10.
- Sizes: accurate integration over a maximum of about 10-100 m and about 1-10 minutes (abstract lines 21-23; lines
  141-142); "a few minutes to a few tens of minutes" (lines 494-498); noise-free accuracy "only a factor of 10-100
  larger than known behavioral abilities" (lines 619-635); behavioural homing after 1-3 m
  random foraging paths without cues (lines 57-60); grid tuning in the dark relatively accurate over about 100 m and
  10 minutes, with olfactory and tactile cues not removed (lines 46-54).
- Conditions: "Larger, less noisy networks occupy the high end of the range, while smaller and more stochastic
  networks occupy the low end" (lines 142-143, 75-76).
- Cannot do: "the duration and length of paths over which coherent grid responses are maintained without any
  external sensory cues is not known" (lines 52-54); no "clear quantitative records of the full range over which rats
  are capable of accurate dead-reckoning" (lines 55-57).
- Depends on: P22-4, P22-6, P22-9, P22-10.
- Place: Introduction lines 46-60; Discussion lines 594-635.

## P22-13. Self-averaging of inputs across the network (X-152)
- What it is: "responses are self-averaging over the full network: if the velocity inputs are unbiased estimators of
  rat movements, but are noisy, or if the velocity inputs to the network are not perfectly balanced in number for all
  directions, the full network will average all its inputs, and the net pattern flow will only reflect this average."
- Law: as quoted (lines 659-663).
- Sizes: none stated.
- Conditions: inputs unbiased; "For accurate position estimation, however, it is important and therefore likely that
  inputs to the network are well tuned" (lines 664-666).
- Cannot do: errors in the velocity input itself are not studied: "Even if the network were a perfect integrator,
  errors in the input would produce an incorrect position estimate" (lines 648-657).
- Depends on: P22-2.
- Place: "Assumptions of the Model", lines 646-666.

## P22-14. Weight variability reshapes the manifold and pins the phase (X-152)
- What it is: "While stochasticity in neural activity causes the network state to drift along the attractor
  manifold, variability in network connectivity modifies the structure of the attractor manifold itself." If weights
  depart much from the translation-invariant form, the pattern "can become pinned at particular phases", reducing
  fidelity to small velocity inputs. Defects from weight imperfections "will not flow in response to velocity inputs,
  and are therefore not expected to produce a systematic defect in the SN response" (lines 576-578).
- Law: none stated.
- Sizes: none stated.
- Conditions: deviation "significantly" from translation invariance (lines 672-677).
- Cannot do: "A question for theory, not addressed in this work, is to estimate the amount of variability in the
  network weights that would be sufficient to reduce the accuracy of integration below that observed" (lines 682-
  686); the level of variability in dMEC weights is unknown (lines 679-682).
- Depends on: P22-7.
- Place: lines 668-687.

## P22-15. Many neurons per network, hence few networks (X-152)
- What it is: accurate integration in each grid network needs many neurons; for a fixed pool, putting neurons into
  each network at the expense of the number of distinct grids "causes a large capacity loss" (citing their 2008
  paper). "In contradiction to optimal capacity considerations, therefore, continuous attractor models predict a
  large membership in each grid network, and correspondingly few different grids."
- Law: as quoted (lines 640-642, 705-707).
- Sizes: 10^3-10^4 neurons per network, "broadly consistent with estimates for the total number of neurons in the
  entorhinal cortex" (lines 690-694).
- Conditions: within dMEC the split between neurons per network and number of networks "is unknown" (lines 700-702).
- Cannot do: whether anatomical islands of cells in layer II correspond to separate attractor networks is left open
  (lines 644-649).
- Depends on: P22-9.
- Place: "Network Size", lines 689-709, 640-649.

## P22-16. The manifold does not depend on where neurons sit in the sheet (X-152)
- What it is: shuffling neuron locations while keeping indices and pairwise weights W_ij removes the visible lattice
  in the sheet but changes no single-neuron response or dynamical property. So the lack of topography seen in
  experiments (neighbours with different phases) "is not a problem for the dynamics"; it becomes a problem of
  learning the weights.
- Law: "The underlying structure of the attractor manifold ... is a function of network connectivity, but does not
  depend on the layout of neurons on the cortical sheet" (lines 676-679).
- Sizes: none stated.
- Conditions: weights and inputs per neuron held fixed (lines 361-365).
- Cannot do: how such a network wires up is not solved here (lines 682-685).
- Depends on: P22-7.
- Place: lines 358-369; "Network Topography", lines 669-685.

## P22-17. A rotating aperiodic precursor cannot teach a periodic network (X-152)
- What it is: a proposed developmental route uses an aperiodic topographic "teacher" network whose pattern should
  translate without rotating, projecting randomly to dMEC where co-active cells wire together. The deterministic
  aperiodic network with a translational shift mechanism "tends to rotate within a few minutes", the short end of
  plasticity time scales; without a shift mechanism, noise-driven rotations "become as likely as translations" and the
  orientation "can decohere in seconds", so "the precursor network pattern will not be able to entrain a periodic grid
  in the target network".
- Law: as quoted.
- Sizes: rotation within a few minutes; decoherence in seconds without shift mechanism (lines 717-728).
- Conditions: "in the absence of anchoring sensory inputs and a velocity coupling mechanism" (lines 730-733).
- Cannot do: developmental constraints "could overrule potential functional preferences" (lines 664-667).
- Depends on: P22-6, P22-10.
- Place: "The Problem of Learning", lines 687-733.

## P22-18. Tests that separate a network attractor from independent-cell models (X-152)
- What it is: predictions, for conditions with spatial cues removed: (a) phase relationships between cells are
  conserved across the manifold; in periodic networks stable "over the time-scale of days", in aperiodic ones 1-10
  minutes; in independent-cell (oscillatory interference) models they random-walk on the time scale of single-cell
  phase drift (lines 512-523, 452-466). (b) Small perturbations, or large ones with no
  component along the manifold, are undone by the network; perturbations along the manifold cause a coherent shift of
  all cells (stimulating some head-direction cells should shift every cell's phase equally) (lines 468-500). (c) All
  cells share one orientation, all phases are represented, and any reproducible irregularity (skew, a local 5-7 defect)
  appears in every cell up to a phase shift (lines 502-516; Figure S5: angles biased from 60 degrees, measurement
  error about 2 degrees; segment lengths 28.8, 27.2, 25.1 / 28.8, 27.5, 25.9 / 29.2, 28.7, 26.1 pixel units, error
  about 1; lines 884-900). (d) Rescaling or rotation of the SN grid in a resized or novel enclosure, or with cue-card
  rotation, comes from amplitude change or rotation of the head-direction/velocity inputs, not from deforming the
  population pattern; so phase relationships stay and velocity modulation of head-direction input along the stretched
  dimension falls by exactly the percentage of stretch (lines 518-593). (e) Silencing spiking inside dMEC (lidocaine)
  without touching its inputs should abolish periodic responses (lines 596-599, 530-535). (f)
  Periodic vs aperiodic: aperiodic networks pin at low velocity, rotate over minutes to tens of minutes, have a wide
  spread of maximal rates (boundary cells receive fading input), and a spontaneous defect flows off the pattern unless
  boundaries are periodic (lines 537-590).
- Law: none stated.
- Sizes: as given in the bullet.
- Conditions: "Unless explicitly specified, all proposed tests are intended for conditions in which external,
  spatially informative cues have been removed" (lines 508-510). Network boundaries "are not related to physical
  boundaries in space" (lines 565-570). A wide rate distribution "does not imply an aperiodic network" (lines 561-563).
- Cannot do: "proof of continuous attractor dynamics ... in the brain has remained elusive" (lines 735-744).
- Depends on: P22-7, P22-2.
- Place: "Predictions of the Attractor Model", lines 500-590; "The Elusive Hypothesis", lines 735-753.

## P22-19. Simulation method: rate dynamics, sub-Poisson spiking by decimation, healing, velocity steps (X-152)
- What it is: the model's equations and procedures.
- Law: (eq. 1) `t dsi/dt z si ~ f(Sum_j Wij sj z Bi)` [tau ds_i/dt + s_i = f(Sum_j W_ij s_j + B_i)], f a rectification
  (f(x) = x for x > 0, else 0) (lines 757-766). Spiking: spike probability per step = f(Sum W_ij s_j + B_i) Delta t,
  s_i increments by 1 per spike and decays as tau ds_i/dt = -s_i (eq. 6) (lines 806-818). CV = 1/sqrt m: simulate a
  Poisson process at rate m x f(...) on sub-steps Delta t/m, keep every m-th spike (lines 821-830).
- Sizes: tau = 10 ms; dt = 0.5 ms (lines 770-772); f always much less than 1/Delta t = 200 (line 812). N = n x n,
  128^2 except where stated (lines 776-778). Initial healing: velocity 0.8 m/s in three directions (0, pi/5, pi/2 -
  pi/5), 250 ms each (lines 843-846). Velocity response: steps of 0.02 m/s, four directions (0, pi/6, pi/3, pi/2),
  5 s steps, second half used (lines 853-861). Orientation from the three Fourier peaks nearest the origin; position
  scale fitted by matching network flow velocity to the rat's (lines 800-810).
- Conditions: the periodic network is made by forming the pattern in an aperiodic network and then applying periodic
  boundaries (lines 837-839).
- Cannot do: topographic arrangement is "not a necessary requirement" but used for visualisation (lines 725-728).
- Depends on: none.
- Place: Methods, lines 755-868.

## P22-20. Why the oscillatory-interference model cannot integrate long (X-152)
- What it is: in theta-oscillation (interference) models, accuracy depends on the phase of the underlying
  oscillation; real theta oscillations are not temporally coherent, so "the model grid cells will entirely lose track
  of the correct phase for the present rat position within that time".
- Law: none stated.
- Sizes: theta phase "decoheres or slips by half a cycle in less than 10 cycles or about 1 second, which corresponds
  to a distance of only 1 meter for a run velocity of 1 m/s" (lines 100-108).
- Conditions: the failure holds "if the participating theta oscillations deviate from pure sine waves" (lines 62-70).
  Earlier attractor models: one integrates velocity poorly due to rotations and nonlinear, anisotropic responses;
  another "includes no neural nonlinearities or variability ... and depends on real-time, continuous modulation of
  recurrent weights" (lines 110-118).
- Cannot do: an integrator "completely dependent on nearly continuous corrections coming from an external source" is
  held "pointless"; models should keep stable grids "for trajectories lasting a few minutes" (lines 120-126).
- Depends on: none.
- Place: Introduction, lines 62-126.

---

# X-153. Moser, Rowland and Moser 2015, "Place cells, grid cells, and memory" (review)

A review of recordings and experiments in the hippocampal-entorhinal circuit; most mechanisms are reported from cited
studies, with few numbers. Lines 1-58 front matter and abstract; 59-82 history; body 84-334; references 342-958 (seen,
not written).

## P22-21. Place cells: a non-topographic map with a unique cell combination per place (X-153 moser-2015)
- What it is: hippocampal cells fire at one or few locations (place fields); fields of neighbouring cells are "no more
  similar than those of cells that were far apart", yet "The combination of cells that were active at each location in
  the environment was unique". Field size increases from dorsal to ventral hippocampus.
- Law: none stated.
- Sizes: none stated (Figure 1: a grid cell recorded in part of a 1.5 m wide enclosure, line 99).
- Conditions: none stated.
- Cannot do: "for the most part, place cells represented current space, not as expected if the function of the
  hippocampus was purely mnemonic" (lines 104-106).
- Depends on: none.
- Place: "PLACE CELLS, SYNAPTIC PLASTICITY, AND MEMORY", lines 86-93, 99-106.

## P22-22. Place cells carry the event at the place, and past and future places (X-153)
- What it is: the same cells that respond to odours, touch or timing fire as place cells when the animal moves, so
  place cells express location "in combination with information about events that take place or took place there".
  Ensembles express locations visited earlier and upcoming ones: firing during maze errors as if at the cell's usual
  location; past and upcoming locations in alternation tasks; carry-over between environments in sequential testing.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P22-21.
- Place: lines 108-120.

## P22-23. A prewired skeletal map, then refined and stored by plasticity (X-153)
- What it is: in a novel environment some place cells have fields at once; others settle after minutes of
  exploration, depending on behaviour and attention. "a skeletal map of a novel environment is drawn from a set of
  preexisting maps, and then gets modified to fit the specifics of the environment through experience-dependent
  plasticity". Blocking NMDA receptors does not much change basic place firing in familiar or novel environments, but
  long-term plasticity mechanisms "are clearly required for the long-term stability of newly formed maps"; the map is
  "stored and stabilized through changes in synaptic weights".
- Law: none stated.
- Sizes: Hill 1978: of 12 cells recorded on entry to a novel environment, 10 had fields immediately (lines 123-124).
  Larger ensembles: fields "often took several minutes of exploration before settling" (lines 124-125).
- Conditions: formation of new stable fields depends on behaviour and attention to spatial features (lines 125-126);
  "the plasticity can occur extremely rapidly" (lines 126-127).
- Cannot do: none stated.
- Depends on: P22-21.
- Place: lines 122-136.

## P22-24. Hebbian sequence learning shifts fields backward along a track (X-153)
- What it is: running A, B, C along a track, cells for A repeatedly activate cells for B, and B those for C; by
  Hebbian plasticity A->B and B->C strengthen, "with the result that place fields of cells A, B, and C are shifted
  forward on the track, against the direction of motion" (asymmetric expansion). Observed experimentally; depends on
  NMDA receptor activation.
- Law: Hebbian strengthening of connections between successively active cells (as stated, lines 139-142).
- Sizes: none stated.
- Conditions: repeated traversals on a linear track (lines 138-139).
- Cannot do: none stated.
- Depends on: P22-23.
- Place: lines 138-144.

## P22-25. Selective attention decides which new maps are kept (X-153)
- What it is: mice that learned a spatial goal task had more stable place fields than mice running without a task;
  when odours were the relevant cues, cells formed stable odour representations and less stable spatial ones, and the
  reverse when space was relevant. "selective attention, and not merely general arousal" is "a major determinant of
  experience-dependent stabilization of hippocampal place maps". "It is simply impossible to remember everything ...
  most memories will fade over time."
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P22-23.
- Place: "MEMORY ENCODING", lines 148-155.

## P22-26. Separate frequency channels for inputs from the two entorhinal subdivisions (X-153)
- What it is: as rats learned an odour-place association, lateral entorhinal cortex and CA1 showed increasing
  synchronous oscillation and more spiking to rewarded odours. Temporal coherence "may allow CA1 cells to respond to
  particular entorhinal inputs at the same time as the cells are closest to firing threshold". Lateral and medial
  entorhinal cortex "may, therefore, convey relevant information to the hippocampus via distinct frequency channels".
- Law: none stated.
- Sizes: lateral entorhinal-CA1 coherence in the 20-40 Hz range; fast gamma in medial entorhinal cortex 60-100 Hz
  (lines 158-161).
- Conditions: coherence grows with learning (lines 158-159).
- Cannot do: stated as a possibility ("may").
- Depends on: none.
- Place: lines 157-162.

## P22-27. Two-stage storage: weak encoding while exploring, consolidation in sharp-wave ripples (X-153)
- What it is: Buzsaki's two-stage model: memory is encoded by weak synaptic potentiation in CA3 during theta mode in
  exploration; later, during sleep and rest, weakly potentiated synapses take part in sharp waves that evoke ripples in
  CA1; ripples occur at a frequency "optimal for induction of long-term potentiation" in CA1's targets, possibly
  cortex, so memory is slowly induced in neocortex. Place-cell sequences are replayed during ripples in the same or
  reverse order; structured replay is seen across many regions, so sequence information may be conferred downstream.
  Disrupting sharp-wave ripples during post-training rest impairs learning (a causal link).
- Law: none stated.
- Sizes: consolidation "can take place hours later" (lines 167-168).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P22-22.
- Place: "MEMORY CONSOLIDATION AND RETRIEVAL", lines 166-176.

## P22-28. Replay that plans: sequences from the current place to the goal (X-153)
- What it is: ripples can activate cells along past and future trajectories. In a large environment with a rewarded
  well, many replay events began at the current location and ended at the goal, and the animal then took the path the
  place cells had laid out. The phenomenon "also depended on previous experience with the environment and the rules of
  the task", so replay "can either lead or follow the behavior once the map of space is established". In humans,
  place cells for where an item was delivered became active during free recall of the item, with a time course like a
  ripple event.
- Law: none stated.
- Sizes: none stated.
- Conditions: needs an established map and experience of the task (lines 182-183). Human free recall "is not likely to
  correspond to sharp-wave ripple events" (lines 189-190).
- Cannot do: "Whether the sharp-wave ripple-mediated replay in rats represents conscious recall is impossible to know"
  (lines 184-185).
- Depends on: P22-27.
- Place: lines 178-192.

## P22-29. Grid cells upstream: non-topographic, scale rising dorsal to ventral, among other cell types (X-153)
- What it is: CA1 isolated from dentate gyrus and CA3 still had place cells, pointing to direct entorhinal input. In
  dorsal medial entorhinal cortex many neurons were as sharply spatial as place cells, with multiple fields forming "a
  regularly spaced triangular or hexagonal grid pattern, which repeated itself across the entire available space".
  Grid cells are non-topographic (neighbours no more alike than distant cells), but grid scale increases from dorsal
  to ventral; earlier recordings missed the pattern "because the period of the firing pattern was too large for
  repeated fields to be observed in conventionally sized recording boxes". Head direction and border cells form part
  of the same network.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: "How place cells are formed from the diversity of cell types remains to be determined" (line 215).
- Depends on: none.
- Place: "UPSTREAM OF PLACE CELLS ...", lines 196-213.

## P22-30. Place fields by summing grids of different spacing; development and border cells qualify it (X-153)
- What it is: proposal: a place field forms by linear combination of grid inputs with a common central peak but
  different spacing and orientation; "because the wavelength of the individual grid patterns is different, the
  patterns cancel each other except at the central peak". Against exclusive grid origin: in rat pups place fields are
  sharp before grids are strongly periodic. Alternatives: weak spatial input plus local hippocampal mechanisms
  (recurrent inhibition, Hebbian plasticity, active dendrites), or border cells, adult-like from the first day out of
  the nest. Likely both grid (self-motion distance) and border (position relative to boundaries) inputs; "Under most
  circumstances, the two classes of input are likely to be coherent and redundant. If one is absent, the other may
  often be sufficient".
- Law: summation with cancellation except at the shared peak (lines 216-219; Figure 2, lines 225-228).
- Sizes: pups leave the nest at 2-2.5 weeks, place fields sharp in a large proportion of cells then; grid strong
  periodicity only at 3-4 weeks (lines 230-232). Grid cells "several times more abundant than border cells" in the
  superficial layers of medial entorhinal cortex (lines 243-245); border-cell projections to hippocampus "may be
  equally dense as those from grid cells" (lines 236-237).
- Conditions: border cells identified "only near the boundaries of the environment", so their contribution "may be
  limited to place cells with peripheral firing fields" (lines 238-240).
- Cannot do: "The exact function of different entorhinal cell types in place-cell formation remains to be
  determined" (line 242).
- Depends on: P22-29.
- Place: lines 215-246.

## P22-31. Remapping: many independent, uncorrelated maps in the hippocampus (X-153)
- What it is: minor changes (enclosure shape, cue card colour, motivational state, behavioural context) make place
  cells start, stop or move their firing; "a new map is installed for each occasion". Maps for different conditions
  are "often completely uncorrelated (global remapping)", "as if a pattern-separation process takes place when
  information enters the hippocampus". "Remapping is, thus, a necessity if place cells express memories."
- Law: none stated.
- Sizes: in CA3 "The overlap between active subsets in two environments is not larger than expected by chance"
  (lines 277-278). "The number of place maps stored in the hippocampus is not known" (line 273).
- Conditions: remapping "is unique to the hippocampus" (line 276).
- Cannot do: none stated.
- Depends on: P22-21.
- Place: "REMAPPING AND MEMORY", lines 250-278; Figure 3 (lines 260-268).

## P22-32. Upstream cells shift together: coherent realignment within an ensemble (X-153)
- What it is: environment changes that cause global remapping in the hippocampus shift grid cells' firing locations,
  but "these changes are always coherent among numbers of grid cells": among cells of similar spacing the
  displacement distance and direction are similar across cells. Head direction cells rotate coherently, keeping their
  pairwise differences; border cells keep same-wall and opposite-wall relations; orientation changes are coherent
  across types (border fields switching wall come with a 180-degree change of head direction and grid cells). Hence
  "remapping is generated not in the entorhinal cortex, but in the hippocampus itself".
- Law: none stated.
- Sizes: 180-degree coherent change (line 286). Figure 3: three grid cells, cross-correlation centres shifted in the
  same direction and distance (lines 262-266).
- Conditions: these early recordings were "all made from the same location and, probably, mostly from a single
  module" (lines 304-305).
- Cannot do: does "not rule out" that realigned entorhinal inputs cause hippocampal remapping (line 289).
- Depends on: P22-29.
- Place: lines 276-287.

## P22-33. Grid modules: discrete scale and orientation, responding independently (X-153)
- What it is: two explanations of remapping with coherent grid realignment: (1) a continuous entorhinal map whose
  different portions are active in different environments; (2) modules responding independently, place cells
  receiving input from several modules, so differential realignment changes the overlap of grid input and which
  hippocampal cells fire. Data support (2): grid cells "cluster into modules with distinct grid scale and grid
  orientation", and modules respond independently: when a square box was compressed to a rectangle, the smallest-
  spacing module kept its firing locations while larger modules "rescaled completely and consistently", shorter
  wavelength in the compressed direction only.
- Law: none stated.
- Sizes: "more than 10-fold increase in the number of grid cells from the same animal" (lines 298-299); "Four modules
  could be detected in most animals, but the number may be larger, considering that only a part of the medial
  entorhinal cortex was sampled" (lines 300-301).
- Conditions: modular organisation "has not yet been observed in any of the other functional cell populations"
  (lines 312-313).
- Cannot do: none beyond the module count caveat.
- Depends on: P22-32.
- Place: lines 289-305. (Existing account round-2 G2 holds the module sizes from Stensola; this text adds the
  compression result and the two-explanation framing.)

## P22-34. Combinatorial remapping from a handful of modules (X-153)
- What it is: modules realign by different amounts and directions between environments; simulations show
  "independent realignment in four or fewer modules is sufficient to generate complete or global remapping"; because
  each module can take many displacements, a handful of modules may "create an enormous diversity of firing patterns".
  "With a modular organization of grid cells, the network may be able to generate not only one map of the external
  environment, but thousands or millions."
- Law: product of states across modules, given as the combination-lock analogy (lines 309-311).
- Sizes: "10,000 combinations may be generated with only four modules of 10 possible values each"; an alphabet of "30
  letters or less" (lines 310-311); four or fewer modules for global remapping (line 308); "thousands or millions" of
  maps (line 332).
- Conditions: modules must realign independently (lines 307-309).
- Cannot do: "The proposed mechanism is only a hypothesis ... Whether hippocampal remapping actually requires
  independent realignment among grid modules remains to be determined"; border cells and others may also induce
  remapping (lines 311-313).
- Depends on: P22-33, P22-31.
- Place: lines 307-313, 331-333.

## P22-35. Connectivity gated in time by oscillations (X-153)
- What it is: "the connectivity of this network is dynamic": whether entorhinal and hippocampal neurons influence
  each other depends on theta and gamma state. Theta is coherent across most of the network; beta and gamma coherence
  is local and fluctuates at subsecond time scales, which "may enable place cells to interact with different
  entorhinal subpopulations at different times". Coincidence of pre- and postsynaptic activity may be needed both for
  strengthening and "for pattern-completion processes during retrieval". Which input (grid or border, which module) a
  place cell follows "may change with time".
- Law: none stated.
- Sizes: subsecond fluctuation (line 318).
- Conditions: during active awake behaviour theta and gamma dominate the spectra (lines 316-317).
- Cannot do: stated as possibilities.
- Depends on: P22-26.
- Place: lines 315-323.

---

# X-154. Moser, Moser and Roudi 2014, "Network mechanisms of grid cells" (review)

A review: the inhibitory attractor mechanism of grid formation and the modular organisation. Lines 1-59 front matter
and abstract; body 61-241; funding 243-246; references 248-504 (seen, not written).

## P22-36. A rigid map: relative phase and orientation kept across environments (X-154 moser-moser-2014-network-mechanisms-of-grid-cells)
- What it is: grid fields are spaced equally at 60 degrees "independently of the animal's speed and running
  direction"; a grid cell varies in three parameters: phase, spacing (frequency), orientation. Unlike place cells
  (different combinations active in each environment), "grid cells are always active and clusters of grid cells
  generally maintain their relative firing locations across environments": cells out of phase in one room are out of
  phase in another; head direction and border cells likewise keep relative orientations. "Absolute parameter values
  ... are set uniquely for each environment, probably by associative plasticity, but within local cell clusters,
  relative differences between cells tend to be preserved." The rigidity gives "a representation of distances,
  directions and geometric relationships that can be read out similarly in all environments".
- Law: none stated.
- Sizes: 60 degrees (line 64).
- Conditions: "within local cell clusters" (line 74).
- Cannot do: none stated.
- Depends on: none.
- Place: section 1, lines 63-75. (Existing account round-2 G1 and G3-G5 name the lattice and the rigid module; this
  text gives the wording and the split absolute-per-environment / relative-preserved.)

## P22-37. Oscillatory interference: the mechanism and why the authors reject it (X-154)
- What it is: in this model class a grid cell's periodicity is an interference pattern within the cell between a
  steady theta oscillation and velocity-controlled theta oscillators whose frequency follows running speed along a
  preferred direction; each gives bands along its direction; oscillators 60 degrees apart give a hexagon. Problems:
  the 60-degree separation "has to be put into the model by hand"; grid cells exist in Egyptian fruit bats without
  persistent theta and in monkeys with intermittent theta, equally periodic with and without theta bouts; whole-cell
  recordings in head-fixed mice in virtual reality show firing fields "only minimally associated with changes in the
  amplitude of theta oscillations", and fields come with ramps of depolarisation lasting the pass through the field.
  The authors hold these "invalidate oscillatory interference as a mechanism for spatial periodicity" (with a cited
  opposite position).
- Law: none stated.
- Sizes: 60 degrees.
- Conditions: the model does explain temporal properties such as theta phase precession (lines 94-95).
- Cannot do: "no implementation of such a mechanism [self-organising 60-degree separation] is yet offered" (lines
  96-97).
- Depends on: none.
- Place: section 2, lines 84-109.

## P22-38. Grids from all-or-none recurrent inhibition (X-154)
- What it is: attractor models make the hexagon emerge from recurrent interactions, "without a need for putting it in
  at any level"; activity moves across the connection matrix with the animal's movement. Early models used Mexican-hat
  connectivity (local excitation between similar phases, global inhibition), but MEC layer II stellate cells show
  almost no excitatory connections. Paired recordings found "a bimodal connectivity pattern where all functional
  connections were inhibitory"; simulations show "competitive inhibitory interactions, with a constant magnitude and a
  fixed radius, are sufficient for neural network activity to self-organize into a stable hexagonal grid pattern":
  activity appears at maximally spaced positions. "the hexagonal pattern emerges as an optimally packed arrangement of
  inhibition circles surrounding activity bumps." It is a special case of Burak and Fiete's weights (a = 0 in their
  eq. 3, steep flanks) and "would be easier to generate ... developmentally". A two-population model also gives grid
  activity and gamma oscillations in one network.
- Law: inhibition of constant magnitude W0 within radius R; "W0 and R control the size of the grid fields and their
  spacing" (Figure 1, lines 133-134).
- Sizes: more than 600 pairs of stellate cells patched (line 119); pattern forms over 500 ms on the neuronal lattice;
  simulated cell over 10 min in a 1.8 m diameter arena (lines 130-133).
- Conditions: neurons arranged on the sheet by spatial phase for display (line 131).
- Cannot do: see P22-39 (needs external drive) and P22-40 (noise).
- Depends on: none (cross-reference P22-1 of X-152).
- Place: section 2, lines 111-145; Figure 1a,b.

## P22-39. A purely inhibitory grid network needs tonic external excitation (X-154)
- What it is: inhibitory-only networks need tonic excitatory drive to keep cells near threshold. Inactivating the
  hippocampus (which projects back via deep MEC layers) abolishes entorhinal grids; the loss comes with a drop in
  grid-cell rates and the appearance of directional tuning in formerly non-directional cells. Removing excitatory drive
  in the model replicates this: below a critical input the sheet's activity "gets easily distorted and hexagonal
  structure is not detectable over time", and head-directional input dominates. Medial septum activity is also needed.
  During constant-direction running, cells tuned to that direction may momentarily regain grid-like activity, so with
  many cells recorded and ordered by phase a hexagon should be visible momentarily.
- Law: none stated beyond the critical input (Figure 1d, lines 135-138).
- Sizes: none stated.
- Conditions: momentary grid visible "provided that the level of noise or other inputs is not too strong" (line 159).
  "A similar effect of removing excitatory input might not be observed in networks with Mexican-hat connectivity"
  (lines 152-153).
- Cannot do: none stated.
- Depends on: P22-38.
- Place: lines 147-159; Figure 1c,d (lines 134-138).

## P22-40. Static noise in connectivity makes attractors drift; remedies proposed (X-154)
- What it is: "The main problem with the attractor framework in our view is that of the sensitivity to noise in
  recurrent connectivity. Static noise in the recurrent connectivity is known to result in unwanted drift". Remedies:
  gain modulation or synaptic facilitation; facilitation alleviates drift in one-dimensional ring attractors of working
  memory. A layered model: 1-D ring attractors produce stripe cells, self-organise to 60-degree separation by
  plasticity, and project to a cell that fires on a hexagonal lattice; developing a 1-D ring's connectivity is "simpler
  than that of a two-dimensional continuous attractor network".
- Law: none stated.
- Sizes: none stated.
- Conditions: "different connectivity patterns (e.g. Mexican-hat versus all-or-none) may have different levels of
  noise tolerance" (lines 162-163).
- Cannot do: "A full model combining ring attractors with imperfect connectivity and synaptic facilitation or gain
  modulation with a self-organizing mechanism is yet to be worked out" (lines 168-169).
- Depends on: P22-38.
- Place: lines 161-169.

## P22-41. Development of grid cells: an open problem (X-154)
- What it is: nearby grid cells do not have nearby phases, so topographic wiring in development "is not likely to
  provide the right answer". One explicit model: spatially modulated input through plastic synapses with adaptation
  makes single grid cells, but with random orientations; recurrent excitatory connections align them.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: open whether the adaptation model works "within the inhibitory network of the MEC" and whether the
  observed connectivity "can be learnt in an unstructured network endowed with Hebbian plasticity on recurrent
  connections and subject to mildly space-modulated external input" (lines 175-177).
- Depends on: P22-38.
- Place: lines 171-177.

## P22-42. Discretisation into modules, so each network keeps one scale and orientation (X-154)
- What it is: in attractor models the match between movement in space and displacement on the neural sheet "can
  probably only be maintained if the grid network has a common grid scale and grid orientation". With spacing and
  orientation varying widely, "Discretization to multiple networks, each with relatively stable anatomy (e.g. same
  connectivity pattern) and physiology (e.g. same velocity couplings) within each module, but not between modules,
  would be a simple way". Recording found discrete steps in scale in every animal; clusters of different scale tended
  to differ in orientation; clusters spanned layers. "The modular nature of the grid map confirms a key prediction of
  the attractor models."
- Law: none stated.
- Sizes: spacing from 20-30 cm to several metres; orientation sometimes differing by 30 degrees (lines 183-184). Cells
  per animal raised "from around 10-20 to almost 200"; nearly 1000 cells from 15 rats; recordings over almost 2 mm
  dorsoventral (more than one-third of MEC's length) and 1 mm mediolateral (almost 50 % of its extent along the dorsal
  border) (lines 189-194). Figure 2b: spacing in four values in one recording (line 205).
- Conditions: smooth gradients would be expected "if the grid pattern was caused entirely by intracellular
  mechanisms" (lines 190-191).
- Cannot do: none stated.
- Depends on: P22-38.
- Place: section 3, lines 181-207. (Existing account round-2 G2: modules in discrete steps.)

## P22-43. How many modules, where, and the sqrt-2 scale ratio (X-154)
- What it is: modules are few; small-spacing modules dominate dorsally and larger ones are recruited ventrally; no
  mediolateral gradient, so modules form horizontal bands parallel to the dorsal border; clusters overlap anatomically,
  especially ventrally ("entangled"), unlike graded sensory maps. Successive spacings form a geometric progression.
- Law: "grid spacing increased from one module to the next by a factor of 1.42, or the square root of 2. The geometric
  progression defined by this scale relationship enables the inner ring of the grid hexagon to exactly double from one
  module to the next" (lines 215-217). Cited theory: "in order to estimate the position from the response of grid
  cells with high resolution, such a modular organization with geometric scaling of grid spacing is required" (lines
  217-218).
- Sizes: "probably less than 10" modules by extrapolation; data cluster into three to four values with large gaps; a
  fifth module probably in one animal; recordings only from the dorsomedial one-third of MEC (lines 208-210). Ratio
  1.42 (line 216).
- Conditions: the extrapolation rests on the dorsal third sampled (line 208).
- Cannot do: the fifth module's fields "were too large to determine conclusively whether they were part of a grid
  pattern" (lines 209-210).
- Depends on: P22-42.
- Place: lines 208-218. (Existing account G2 gives 1.40-1.43 and module counts from round 2; this text gives 1.42 with
  the doubling of the inner ring and the band layout.)

## P22-44. Two ways an attractor sets grid spacing (X-154)
- What it is: (1) gain of the velocity-dependent head-directional signal: a stronger signal translates the pattern
  faster and makes single-cell field spacing smaller, so modules could be networks with similar connectivity but
  different amplification of speed input; (2) strength or extent of recurrent inhibition: a wider radius changes the
  spacing of the stationary pattern, so modules would be sub-networks with different connectivity.
- Law: spacing falls as velocity gain rises (lines 220-221); spacing set by inhibition width or radius (lines 223-224).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: "Detailed anatomical studies as well as experiments ... will be necessary to distinguish between these
  different possibilities" (lines 225-226).
- Depends on: P22-38, P22-42.
- Place: lines 220-226. (Cross-reference X-152 P22-2: single-neuron spacing from population period and flow gain.)

## P22-45. Modules respond independently, and the hippocampal consequence (X-154)
- What it is: scale steps coincide with changes in orientation, in elliptic distortion and in theta-frequency
  modulation. Compressing the square box to a rectangle: the smallest module did not reorganise; all cells in larger
  modules "rescaled completely, maintaining the original number of grid fields in the compressed direction with smaller
  inter-field distances". Place cells likely take convergent input from several modules; independent module responses
  in a new or altered environment "will likely activate a new subset of place cells at each location"; "Every relative
  shift in phase, orientation or scale of two or more grid modules might lead to a complete replacement of the active
  hippocampal place-cell population", giving many co-activity patterns; this "may have been the mechanism" by which
  the hippocampus took on episodic memory.
- Law: none stated.
- Sizes: simulations say the number of modules needed is "very small, not very different from the number of modules
  observed" (lines 238-239).
- Conditions: modules respond independently (proof-of-principle, lines 231-232).
- Cannot do: the hippocampal consequence is stated as likely, not shown (lines 236-241).
- Depends on: P22-42, P22-43.
- Place: lines 228-241. (Cross-reference X-153 P22-33, P22-34.)

---

# X-155. Massini, "Residue Number System", Intensive Computation lecture 6, Sapienza Rome 2022-23 (slides)

Slides on computer arithmetic (after Koren ch. 11 and Parhami ch. 4). Read whole, slides 1-34, lines 1-680. The plain
copy loses superscripts (`22` is 2^2, `23` is 2^3, `32` is 3^2, `2k` is 2^k, `24-1` is 2^4-1) and the symbol fonts:
the congruence sign, the mixed-radix formula (lines 573, 609-620) and the Chinese remainder theorem (lines 663-666)
are not legible; where they are lost this account says so and gives only what the worked examples show. The PDF could
not be rendered as pages here (no page renderer on the machine).

## P22-46. Carry-free arithmetic, at the price of comparison, sign and division (X-155 rns-rome-lecture6-2023)
- What it is: in a residue number system (RNS) "additions, subtractions, and multiplications are inherently
  carry-free"; "other operations like division comparison and sign detection are complex and slow"; fractions are
  inconvenient.
- Law: none beyond the statement.
- Sizes: none stated.
- Conditions: attractive "For special-purpose applications, such as many types of digital filters, in which the number
  of additions and multiplications is much greater than invocations of magnitude comparison, overflow detection,
  division and alike" (lines 33-37).
- Cannot do: comparison, sign detection, overflow detection, division cheaply; fractions (lines 27-31).
- Depends on: P22-47.
- Place: slide 3, lines 21-37.

## P22-47. Residues, dynamic range and uniqueness from pairwise coprime moduli (X-155)
- What it is: a and b are congruent modulo m if m divides a - b; with a = qm + r, r = |a|_m is the residue; the base
  of an RNS "is not a single radix but a tuple of integers". With N pairwise relatively prime moduli, X is written <x1;
  ...; xN>, xi = |X|_mi. Every X < M has a unique representation; with moduli not pairwise prime, two or more numbers
  share a representation.
- Law: M = m1 x m2 x ... x mN, "the dynamic range", range of representation [0, M-1] (lines 81-84). Uniqueness proof:
  equal residues give |X1 - X2|_mi = 0 for all i, so X1 - X2 is a multiple of lcm(mi) = M for coprime moduli, which
  cannot hold for X1, X2 < M (lines 102-115).
- Sizes: {2, 3, 5}: M = 30; 8 = <0, 2, 3>, 16 = <0, 1, 1> (lines 91-93). Table N = 0-15 for {2, 3, 5} against {2, 4,
  6}: in the second, 0 and 12 both give <0, 0, 0> (lines 130-164). Modulus 1 excluded ("only trivial congruences",
  lines 56-57). Least positive residues {0, ..., m-1} (lines 72-73).
- Conditions: moduli pairwise relatively prime (lines 78-79, 120-122).
- Cannot do: non-coprime moduli do not give unique codes (lines 120-122).
- Depends on: none.
- Place: slides 4-9, lines 40-164.

## P22-48. Signed range and the additive inverse (X-155)
- What it is: nonnegative integers use [0, M-1]; for negatives the range is split; the negative of a number is its
  additive inverse, "obtained by complementing the residues with respect to its modulus". Radix complement,
  diminished-radix complement or sign-and-magnitude may be used, with merits as in conventional systems.
- Law: "[-(M-1)/2, (M-1)/2] if M is odd"; "[-M/2, (M-1)/2] if M is even" (lines 185-188). The formula for the inverse is
  not legible in the copy (lines 213-215).
- Sizes: {2, 3, 5}, M = 30: 16 stands for -14, 17 for -13, 18 for -12 (lines 188-192).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P22-47.
- Place: slides 10-11, 23; lines 167-221, 451-458.

## P22-49. Choosing the moduli: many small moduli are fast but cost units and conversion steps (X-155)
- What it is: "To reduce the execution time of additions and multiplications, then a large number of small moduli is
  desirable"; "the execution time is determined by the largest module". But many small moduli need "more units, one for
  each module" and increase conversion time, "since a sequential procedure whose number of steps depend on the number
  of modules is required". Objectives: representational efficiency and complexity of arithmetic.
- Law: time set by the largest modulus (line 231); conversion steps grow with the number of moduli (lines 236-238).
- Sizes: none here (see P22-50).
- Conditions: residues are coded in binary and operated on in binary (lines 240-241).
- Cannot do: none stated.
- Depends on: P22-47.
- Place: slide 12, lines 224-246.

## P22-50. A worked choice of moduli for the range [0, 100000) (X-155)
- What it is: picking primes in sequence until the range is covered, then trimming, combining and using prime powers to
  cut bits and balance widths.
- Law: none beyond M = product.
- Sizes: binary needs 17 bits. Primes 2 to 13: M = 30030 (too small); add 17: M = 510510, "more than 5 times larger
  than needed". Drop 5: <17, 13, 11, 7, 3, 2>, M = 102102, 5 + 4 + 4 + 3 + 2 + 1 = 19 bits, speed set by the 5-bit
  residue. Combine 2 and 13, 3 and 7: <26, 21, 17, 11>, M = 102102, still 19 bits but "two fewer modules". Prime powers
  first (3 and 2^2 instead of 2 and 3; 2^3 and 3^2 after 5 and 7): <13, 11, 3^2, 2^3, 7, 5>, M = 360360 (3.6 times too
  large). Replace 9 by 3, combine 5 and 3: <15, 13, 11, 2^3, 7>, M = 120120, 4 + 4 + 4 + 3 + 3 = 18 bits; largest
  residue 4 bits instead of 5, so also faster (lines 251-318).
- Conditions: "powers of two prime numbers are relatively prime" (line 293, read: powers of two different primes).
- Cannot do: none stated.
- Depends on: P22-47, P22-49.
- Place: slides 13-16, lines 249-318.

## P22-51. Balance and representational efficiency; low-cost moduli 2^k and 2^k - 1 (X-155)
- What it is: moduli should give efficient binary codes and be balanced ("differences between the moduli is as small as
  possible"). Representational efficiency of a modulus m coded in b bits is m / 2^b. Moduli 2^k or 2^k - 1 maximise it
  and keep residue arithmetic close to ordinary arithmetic modulo a power of 2 ("low-cost modules"). Only one modulus
  can be of form 2^k; others 2^k - 1, 2^l - 1, chosen coprime.
- Law: "2^j - 1 and 2^k - 1 are relatively prime if and only if j and k are relatively prime" (lines 373-374). "a
  representational efficiency better than 50% leads to the waste of no more than 1 bit in number representation"
  (lines 399-400).
- Sizes: 13 and 17: M = 221, 4 + 5 = 9 bits, efficiencies 13/16 and 17/32; 13 and 16: 16/16 but range 208; 15 and 16:
  15/16 and 16/16, M = 240 (lines 327-350). 2^4-1 = 15 = 3x5; 2^5-1 = 31 prime; 2^6-1 = 63 = 3x7; 2^7-1 = 127 prime;
  2^8-1 = 255 = 3x5x17 (lines 381-389). <2^5, 2^5-1, 2^4-1, 2^3-1> = <32, 31, 15, 7>: 5 + 5 + 4 + 3 = 17 bits, M =
  104160 > 2^16, efficiency "close to 100% and no bit is wasted" (lines 391-397). Moduli sets {2^n - 1, 2^n, 2^n + 1}
  "among the most popular" (lines 408-409).
- Conditions: four considerations: adequate range with unique codes; binary efficiency and balance; compatibility of
  RNS arithmetic units with conventional ones; size of individual moduli (lines 411-422).
- Cannot do: "not all pairs of numbers of the form 2^i - 1 are relatively prime" (lines 370-371).
- Depends on: P22-49.
- Place: slides 17-21, lines 321-422.

## P22-52. No carries between digits, but carries within a digit (X-155)
- What it is: "RNS-arithmetic operation like addition, subtraction and multiplication do not require carries between
  digits. But, this is true only between digits": each digit is binary, so carries occur between its bits; hence
  moduli should not be too large. Small digits allow "cost-effective table-lookup implementations".
- Law: as quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P22-46.
- Place: slide 22, lines 425-438.

## P22-53. Digit-wise add, subtract, multiply, and the adders per modulus form (X-155)
- What it is: addition adds corresponding digits with no carry into the next position; subtraction adds the additive
  inverse of the subtrahend; multiplication multiplies corresponding digit pairs modulo their modulus. For m = 2^k an
  ordinary binary adder is used and the inverse is the 2's complement; for m = 2^k - 1 an adder with end-around carry
  and the 1's complement (m - c = 2^k - 1 - c).
- Law: digit-wise operation modulo each mi (lines 463-467, 535-538); inverse for 2^k - 1: m - c = 2^k - 1 - c (line
  510).
- Sizes: {2; 3; 5; 7}, M = 210: 17 = <1; 2; 2; 3>, 19 = <1; 1; 4; 5>, 36 = <0; 0; 1; 1>; -17 = <1; 1; 3; 4>, -19 = <1;
  2; 1; 2>; 19 - 17 = 2 = <0; 2; 2; 2>; 17 - 19 = -2 = <0; 1; 3; 5>; 11 = <1; 2; 1; 4>, 13 = <1; 1; 3; 6>, product
  "323" = <1; 2; 3; 3> (as on the slide, lines 540-546). Mod 7: 6 - 4 as 110 + 011 with end-around carry = 010 (lines
  512-528; the copy shows the complement of 100 as 001, as printed).
- Conditions: subtraction "Easy for numbers in diminished-radix complement or radix complement notation"; "More
  expensive for sign-and-magnitude representation" (lines 496-500).
- Cannot do: see P22-54.
- Depends on: P22-47, P22-48.
- Place: slides 24-27, lines 461-546.

## P22-54. Comparison is hard because the code is not positional (X-155)
- What it is: division is subtractions, magnitude comparisons and quotient-digit selections; "comparison in RNS is a
  difficult operation, because RNS is not positional or weighted".
- Law: none stated.
- Sizes: in {2; 3; 5; 7}, <0; 0; 1; 1> = 36 "is almost twice" <1; 1; 4; 5> = 19, "but this is far from apparent"
  (lines 558-561).
- Conditions: none stated.
- Cannot do: magnitude comparison, sign detection, division directly in residues (lines 448-449, 551-561).
- Depends on: P22-46.
- Place: slide 28, lines 549-561.

## P22-55. The associated mixed-radix system makes magnitude visible (X-155)
- What it is: comparison, sign and overflow detection "can be facilitated by converting the given residue
  representations into the associated mixed-radix system", a weighted system whose digits have the same ranges as the
  RNS digits. "With MRS the magnitude comparison is straightforward." Conversion: the lowest MRS digit equals the
  lowest residue; subtract it from both representations, divide both by the first modulus, and repeat; the division
  ("scaling") is done by multiplying each residue by the multiplicative inverse of the modulus with respect to each
  other modulus.
- Law: the weighted formula is not legible in the copy (lines 573, 609). Worked example, moduli (8|7|5|3): (0 | 3 | 1
  | 0) = 0x105 + 3x15 + 1x3 + 0x1 = 48 (line 580, multiplication signs lost in the copy), so the weights are 105, 15,
  3, 1.
- Sizes: 48 = <0; 6; 3; 0> RNS = (0 | 3 | 1 | 0) MRS; 45 = <5; 3; 0; 0> RNS = (0 | 3 | 0 | 0) MRS (lines 590-600).
  Inverses of 3 relative to 8, 7, 5 are 3, 5, 2, since (3x3) mod 8 = (3x5) mod 7 = (3x2) mod 5 = 1 (lines 624-627).
- Conditions: none stated.
- Cannot do: none stated; the procedure is sequential over the moduli (P22-49).
- Depends on: P22-47, P22-53.
- Place: slides 29-31, lines 564-627.

## P22-56. Forward and reverse conversion; reverse conversion is the main obstacle (X-155)
- What it is: forward conversion divides by each modulus and keeps the remainders; costly in an arbitrary radix with
  arbitrary moduli, efficient in radix 2 (or a power of 2) with moduli like 2^n - 1. Reverse conversion "is more
  difficult and so far has been one of the major impediments to the adoption use of RNS": either via the mixed-radix
  digits and their weights, or with position weights from the Chinese remainder theorem.
- Law: CRT stated on the slide but not legible in the copy; the legible remainder defines a quantity as M divided by a
  modulus and another as "the multiplicative inverse ... with respect to" that modulus (lines 662-666).
- Sizes: none stated.
- Conditions: efficiency of forward conversion depends on radix and moduli form (lines 638-644).
- Cannot do: as quoted (lines 651-653).
- Depends on: P22-55.
- Place: slides 32-33, lines 630-666. Slide 34 is an exercise (RNS <13; 11; 8; 7>, x = 68, y = 23), lines 669-680.

---

# X-157. Touretzky, "Grid Cells and Path Integration", CMU 15-883 lecture 3.7, October 2023 (slides)

Slides, read whole, lines 1-443 (36 slides). Many slides are figures with no text in the copy (slides 3, 6, 7, 8, 15,
19, 21, 22, 30, 31); their titles are the only content.

## P22-57. The path integrator is not in the hippocampus: five criteria (X-157 touretzky-cmu15883-hc-gridcells)
- What it is: early proposals put the path integrator in hippocampus. "accurate path integration on one map is hard.
  Doing it on multiple co-existing maps is much harder!" (not enough connections; "Won't work for spontaneously created
  maps"). So the integrator "must be independent of hippocampus". Criteria (Redish and Touretzky 1997): (1) input from
  the head direction system; (2) activity correlated with position that "doesn't remap across environments"; (3)
  self-motion input from motor and vestibular systems; (4) updates position from self-motion cues; (5) output to an
  area associated with the place code. Conclusion slide: "The Moser lab has found the path integrator."
- Law: the five criteria.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: slides 4-5, 26; lines 30-56, 318.

## P22-58. Grid cell properties as listed (X-157)
- What it is: grids are hexagonal and independent of arena size; spacing increases dorsal to ventral in discrete steps;
  nearby cells have different phases; grids persist in the dark; grid structure "is expressed instantly in novel
  environments"; grids can have different orientations (modular, Stensola 2012, after reports of a common orientation);
  grids keep alignment with visual landmarks (cue card rotated 90 degrees rotates the fields; map B rotated by -90
  degrees matches A and A'); "Different peaks in the grid have different amplitudes, reproducible across trials.
  (Suggests sensory modulation.)"; near a defined reward location grid cells fire at higher rates (Butler 2019).
- Law: none stated.
- Sizes: 90 degrees cue rotation (lines 108-112).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: slides 6-11, lines 59-119.

## P22-59. Many bumps on one sheet (Fuhs and Touretzky 2006) (X-157)
- What it is: "Concentric rings of excitation/inhibition cause circular bumps to form. Most efficient packing of
  circles in the plane is a hexagonal array. Offset inhibition will cause the bumps to move." Four preferred
  directions; "At every point where four pixels meet, all four preferred directions are represented"; "Velocity tuning
  of cell must match direction of inhibitory component of weight matrix". "Inhibition around the periphery allows bumps
  to smoothly 'fall off the edge'", and single cells show a hexagonal grid as bumps move over the sheet.
- Law: none stated.
- Sizes: four preferred directions (line 147).
- Conditions: velocity tuning matched to the offset (lines 154-156).
- Cannot do: see P22-63 (no common orientation; can rotate; heptagons possible).
- Depends on: none.
- Place: slides 12-14, lines 122-174. (Cross-reference X-152 P22-1, P22-2, P22-5.)

## P22-60. Place fields from conjunction of grid scales; resetting some grids gives partial remapping (X-157)
- What it is: "Conjunction of Multiple Grid Scales Yields Place Fields" (McNaughton 2006, figure only). In the Fuhs-
  Touretzky model, "Place code is more similar as more grids are reset"; partial remapping in double cue rotation
  experiments "could be explained by different grids aligning with different cue sets (local vs. distal.)"; alignment
  "could be in terms of phase or orientation".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P22-59.
- Place: slides 15-16, lines 177-196. (Cross-reference X-153 P22-30, P22-34.)

## P22-61. Sensory modulation over the grid population: random input patterns told apart (X-157)
- What it is: 100 random input patterns over the grid cell population; correlations between two presentations of the
  same pattern (B1/D1), with the next closest matching pattern (B2/D2), and all off-diagonal (B3/D3), from the whole
  population (A, B) and from only 20 active cells (C, D).
- Law: none stated (results are in the figure, not in the copy).
- Sizes: 100 patterns; 20 cells sampled (lines 202-209).
- Conditions: none stated.
- Cannot do: the copy holds no result values.
- Depends on: P22-59.
- Place: slide 17, lines 199-221.

## P22-62. One bump on a learned torus (McNaughton 2006): development, then velocity drive (X-157)
- What it is: toroidal connectivity "produces a rectangular grid of firing fields" (a hexagonal grid needs a mapping
  shown only as a figure, slide 19). Development stage: a hexagonal array of bumps forms spontaneously in a "Turing cell
  layer"; it "drifts randomly but only by translation, not rotation"; "Hebbian learning trains the grid cells on the
  toroidal topology induced by the repeating activity patterns". Mature stage: the Turing layer is gone and velocity
  modulates activity. Both models require some velocity-modulated grid cells, confirmed by Sargolini 2006 (some layer
  III cells are grid x head direction cells, sensitive to running speed). "Velocity Gain Can Determine Grid Spacing":
  "Cells with tighter packed grids should show greater firing rate variation with velocity"; some evidence in dorsal vs
  ventral place cells.
- Law: tighter grids imply greater rate variation with velocity (lines 275-276).
- Sizes: none stated.
- Conditions: the development stage needs drift by translation only (lines 245-247).
- Cannot do: none stated here (cross-reference X-152 P22-17, which argues an aperiodic precursor rotates).
- Depends on: none.
- Place: slides 18-23, lines 222-281.

## P22-63. Differences between the two attractor models, and open questions (X-157)
- What it is: Fuhs-Touretzky: "No common grid orientation (confirmed by Stensola et al. 2012)", "Grids can rotate",
  "Irregular patterns (heptagons) are possible". McNaughton: "Grids share same orientation due to common training
  signal", "Grids are fixed by the wiring", "Hexagonal pattern enforced by torus". Open questions: can grids shift
  relative to each other across environments; if not, what stops them ("Boundary effects?") and how the phase
  relationship is enforced; "Does velocity gain govern grid spacing? (Bump spacing constant.)"; "Are heptagons real?"
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: the questions are left open.
- Depends on: P22-59, P22-62.
- Place: slides 24-25, lines 284-313.

## P22-64. Multiple grids give fine position over a large area with few units (X-157)
- What it is: "Use of multiple grids allows fine-grained representation of position over a large area with a reasonable
  number of units." On accuracy: "Error must eventually accumulate"; "Even in the dark, rodents have sensory cues, so
  limited accuracy of a pure integrator may be okay."
- Law: none stated.
- Sizes: "How many grids? There is room for at least a dozen." (line 323).
- Conditions: none stated.
- Cannot do: the slide gives no read-out or error figure.
- Depends on: P22-58.
- Place: slide 26, lines 316-334. (Existing account GC-A, G7: the range law; this slide gives no law.)

## P22-65. Oscillatory interference (Burgess 2007): mechanism, reset and open issues (X-157)
- What it is: a somatic oscillator entrained to theta (possibly paced by medial septum) and a dendritic oscillator at a
  slightly higher frequency; their sum sets activation and spike timing, and spikes precess relative to theta peaks. In
  2-D the dendritic frequency is modulated by speed and heading; with headings perpendicular to the preferred direction
  the two oscillators stay in phase. Each dendritic oscillator interferes with the somatic one; "The Product of
  Interference Patterns 60o Apart Gives Hexagonal Bumps" (thresholded). Drift "due to accumulated error ... can be
  corrected by resetting the phases of the dendritic oscillators when the rat is at a known location." For realism:
  layer II stellate cells have subthreshold oscillations; frequency correlates with grid size; it depends on the
  h-current time constant, which varies dorsoventrally; the model explains phase precession.
- Law: `wd = ws +  scos( - d)` as in the copy, symbols lost (line 370); legible part: dendritic frequency = somatic
  frequency + (a factor) x s cos(heading - preferred direction), with s the speed (lines 364-370).
- Sizes: interference patterns 60 degrees apart (line 387); "Separation by At Least 20o Suffices" with three dendritic
  oscillators (lines 400-404).
- Conditions: perpendicular headings leave phases unchanged (lines 372-373).
- Cannot do: "No evidence yet for independent oscillators with different frequencies in different dendritic branches";
  "The model treats each grid cell independently. Unlike the attractor model, there is no required interaction between
  grid cells"; "How should cells interact to stabilize the grid?"; "Is the grid reset mechanism realistic?" (lines
  432-441).
- Depends on: none.
- Place: slides 27-36, lines 337-441. (Cross-reference X-152 P22-20, X-154 P22-37.)
