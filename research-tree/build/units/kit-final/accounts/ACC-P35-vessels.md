# ACC-P35: the branching of blood vessels (how a branching supply network is sized, grown and pruned)

Reader P35, step 2 of the kit's final-design round (brief `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`).
Field account: none existed for this field, so rule 2 of the brief did not apply. Plain copies used: `text.txt` beside
each original under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\vessels\<key>\`. Line
numbers below are lines of that plain copy. Lines 1 to about 180 of each copy are web-page navigation; the reference
lists are read through and hold no mechanism.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-189 | secomb-hemodynamics-2016 | 2105 | 1-2105 | 26 (P35-1 to P35-26) |
| X-181 | capillary-pruning-2020 | 3753 | (see below) | (see below) |
| X-188 | savage-deeds-fontana-2008 | 1586 | (see below) | (see below) |
| X-186 | pries-secomb-physiology | 847 | (see below) | (see below) |

(The table is completed at the end of the file, after the last text.)

---

# X-189. Secomb 2016, "Hemodynamics", Compr Physiol 6:975-1003 (secomb-hemodynamics-2016)

A review of the physical principles of the distribution of blood flow and pressure: the pressure from the heart, the
flow properties of blood, the geometry and mechanics of vessels (lines 177-185). Biological processes are "not
discussed in depth"; the heart's own mechanics is not covered (lines 191-193). Figure 8 (vessel numbers and geometry
by class) is an image and its numbers are only partly in the text (lines 697-710).

## P35-1. The vessel network as a network of resistances; occlusion and steal (X-189 secomb-hemodynamics-2016)
- What it is: flow resistance R of a vessel is pressure drop over flow; a network of vessels behaves as resistors fed
  and drained by known pressures. Raising the resistance of one segment (constriction, thrombus, lesion) lowers flow
  in all dependent segments of a tree-like structure; lowering resistance on one pathway (e.g. an arteriovenous shunt)
  raises flow on it and lowers flow on parallel pathways: flow is "stolen" from them.
- Law: "R=Δp/Q" (Eq. 1); "Rseries=R1+R2 and Rparallel=R1R2/(R1+R2)" (Eq. 2).
- Sizes: none stated for the network itself.
- Conditions: Eq. 1 "is strictly valid only when flow does not vary with time"; resistance is approximately
  independent of flow rate "under a broad range of conditions" and depends only on geometry and blood viscosity
  (lines 229-231). The resistor view "is simplistic for many reasons" but is "an essential basis" for how flow is
  controlled by contraction or dilation and disturbed by blockage (lines 273-276).
- Cannot do: does not represent time-varying flow (acceleration), non-Newtonian blood, wave effects (later sections).
- Depends on: P35-3 (resistance from geometry).
- Place: section "Basic concepts of hemodynamics", Eqs. 1-2, Figure 1; lines 213-251, 273-276.

## P35-2. Whole-circulation resistance sets the pressure the pump must make (X-189)
- What it is: the peripheral circulation taken as one resistance; total peripheral resistance depends on vessel
  geometry (including vascular tone) and blood flow properties and "determines the pressure that the left heart must
  generate in order to provide a given level of cardiac output".
- Law: "TPR=(MAP−CVP)/CO" (Eq. 3); "PVR=(MPAP−PWP)/CO" (Eq. 4); MAP "often defined as 2/3 of diastolic blood
  pressure plus 1/3 of systolic pressure".
- Sizes: pressure drop across the lungs "typically about 10 mmHg"; across the systemic circulation "typically about
  100 mmHg"; PVR "typically about one tenth of systemic TPR", "although wide variations can occur" (lines 269-271).
- Conditions: none stated beyond the time-average approximation of MAP.
- Cannot do: none stated.
- Depends on: P35-1.
- Place: Eqs. 3-4; lines 253-271.

## P35-3. Poiseuille's law: resistance goes as the inverse fourth power of diameter (X-189)
- What it is: in steady laminar flow in a uniform tube, flow rises with the fourth power of diameter at fixed pressure
  gradient; resistance therefore "is sensitively dependent on the diameter D". Consequence stated: "blood flow can be
  modulated over a wide range by relatively small changes in the diameters", and "precise control of vessel diameters
  is needed in order to achieve a given distribution of blood flow rates in a network of vessels. Lack of such control
  can lead to maldistribution of blood flow."
- Law: "Q=(π/128)ΔpD⁴/(Lμ)" (Eq. 22); velocity profile "v(r)=Δp/(4Lμ)(a²−r²)" (Eq. 27, parabola); "vmax=Δpa²/(4Lμ)"
  (Eq. 28); "Q=(π/8)Δpa⁴/(Lμ)" (Eq. 29); "vmean=Δpa²/(8Lμ)" = half the centre-line velocity (Eq. 30);
  "R=Δp/Q=128Lμ/(πD⁴)" (Eq. 31).
- Sizes: "a 16% decrease in diameter gives a doubling of flow resistance" (line 621).
- Conditions: assumes "the tube is a uniform rigid circular cylinder; the fluid is Newtonian; the flow is steady ...
  laminar ... and the flow is not subject to entrance effects" (lines 554-555); these "are violated to some extent in
  the circulatory system" but the law "remains a central result". For vessels "with diameters below about 300 μm" the
  resistance "deviates significantly from that predicted by Eq. (31)" (lines 691-693; see P35-24).
- Cannot do: non-Newtonian, pulsatile, entrance and suspension effects (handled in P35-5, P35-17, P35-18, P35-22-24).
- Depends on: P35-4 (force balance).
- Place: section "Steady laminar flow in a uniform tube"; Eqs. 22-31; lines 543-628.

## P35-4. Shear stress in tube flow, linear in radius, maximum at the wall (X-189)
- What it is: a force balance on a cylinder of fluid gives a shear stress that rises linearly from zero at the centre
  line to a maximum at the wall; this result does not depend on the fluid being Newtonian.
- Law: "τ=rΔp/2L" (Eq. 23); wall shear stress "τw=DΔp/4L" (Eq. 24; printed "DDp/4L"); gravity by replacing p with
  "p′ = p + ρgz"; Newtonian "τ=−μ dv/dr" (Eq. 25).
- Sizes: none stated.
- Conditions: steady flow (acceleration zero); gravity neglected unless p′ used.
- Cannot do: none stated.
- Depends on: none.
- Place: Eqs. 23-26, Figure 5; lines 559-596, 625-628.

## P35-5. Bulk viscosity of blood: rise with hematocrit, shear-thinning from aggregation and deformation (X-189)
- What it is: red blood cells set blood's viscosity and its non-Newtonian behaviour. At low shear rates cells
  aggregate into rouleaux that interfere more with the shear flow, raising viscosity; aggregates break up at
  relatively low shear stress. At higher shear rates cells deform like fluid drops and align with the flow, lowering
  viscosity. Both make viscosity fall with rising shear rate ("shear-thinning").
- Law: viscosity "μ=τ/γ̇" (Eq. 9); log viscosity fitted against hematocrit with "a fifth-order polynomial" per shear
  rate (Chien et al.).
- Sizes: blood "about 45% by volume of cellular components" (line 632); water viscosity "about 0.001 Pa·s (1 cP) at
  20 C and about 0.0007 Pa·s (0.7 cP) at 37 C" (lines 388-389); shear rates tested "0.052 to 52 s−1" (line 648) and
  "0.01 to 1000 s−1" (line 660); at 5.2 and 52 s−1 the dependence on hematocrit is "almost exponential for
  hematocrits from zero to 80%" (line 650); hardening with "0.5% glutaraldehyde" (line 673); suspensions at
  "hematocrit of 45%" in "11% albumin-Ringer" (lines 661-662); aggregation effect "negligible for shear rates larger
  than 10 s−1" (line 681); viscosity "approaches an almost constant value for shear rates above about 100 s−1"
  (line 688); shear rates in arteries and veins "in the range of hundreds or thousands" s−1 (line 687).
- Conditions: blood may be treated as Newtonian "for many situations", e.g. arteries; non-Newtonian effects matter
  when flow "drops to a very low level" or in local low-shear regions (lines 688-689). Bulk viscosity holds only
  where vessel dimensions are much larger than the cells (lines 642, 691).
- Cannot do: does not hold in narrow tubes (non-continuum; P35-22-24).
- Depends on: none.
- Place: section "Bulk viscosity of blood", Figures 6-7; lines 630-693.

## P35-6. Numbers and sizes through the branching tree: area grows as vessels multiply, velocity falls (X-189)
- What it is: from aorta to capillaries vessels shrink and multiply; because the capillaries are so many, their total
  cross-section far exceeds the aorta's, and since the same cardiac output passes through both, velocity in the
  capillaries is correspondingly lower.
- Law: continuity (same flow through aorta and the capillary bed); stated, no formula number.
- Sizes: vessel lengths and diameters "both decrease by about three orders of magnitude from the aorta to the
  capillaries"; cross-section of single vessels decreases "by a factor of 10⁶"; "about 10⁹ capillaries"; total
  capillary cross-section "about 1000 times larger than that of the aorta"; velocity "about 1000 times slower";
  canine cardiac output "2 l/min"; velocity "from about 40 cm/s in the aorta to less than 1 mm/s in the capillaries"
  (lines 698-702). Data from the canine mesenteric bed (Mall 1888).
- Conditions: the dog, mesenteric bed (Figure 8 legend, lines 708-710).
- Cannot do: the per-class numbers are in Figure 8, which is not in the text.
- Depends on: none.
- Place: section "Distribution of flow parameters in the circulatory system", Figure 8; lines 695-710.

## P35-7. Arterio-venous asymmetry: veins wider, pressure drop concentrated in small arteries and arterioles (X-189)
- What it is: veins are about twice the diameter of the corresponding arteries while carrying the same flow over the
  same length; by Poiseuille the resistance is therefore much larger on the arterial side, so the pressure drop is
  concentrated "in the small arteries and arterioles". Consequences stated: blood volume and transit time weighted to
  the venous side; capillary pressure lower than the arterio-venous mean, which matters for tissue fluid balance; and
  since most resistance is in the small arteries and arterioles, "active control of the diameters of these vessels has
  the potential to modulate blood flow over a wide range".
- Law: Eq. 31 applied to paired vessels; veins at twice the diameter give "a 4-fold reduction in flow velocity, a
  16-fold reduction in flow resistance (Eq. (31)), and an 8-fold reduction in wall shear stress (Eq. (32))"
  (lines 1292-1293).
- Sizes: venous diameter "typically about twice" arterial (line 713); symmetric capillary pressure would be "about
  50 mmHg"; actual "about 30 mmHg" (lines 717-718). Figure 9: pressure against diameter from model calculations for
  "six mesenteric networks" and other studies (lines 726-727).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P35-3.
- Place: lines 712-727; 1291-1294.

## P35-8. Wall shear stress roughly constant through the arterial tree; diameter set by sensing shear (X-189)
- What it is: on the arterial side the fall in velocity parallels the fall in diameter, so velocity over diameter is
  about constant and therefore wall shear stress "remains roughly constant throughout the arterial tree, down to the
  capillaries". The text states this "is consistent with the concept that blood vessels sense and respond to levels of
  wall shear stress, and that this mechanism plays an important role in determining the structural diameter of blood
  vessels" (Rodbard 1975). On the venous side shear stress is significantly lower.
- Law: "τw=32μQ/(πD³)=8μvmean/D" (Eq. 32).
- Sizes: typical wall shear stress in arteries and arterioles "from almost 100 dyn/cm² (10 Pa) in mice and rats to less
  than 10 dyn/cm² (1 Pa) in dogs and humans" (lines 736-737).
- Conditions: arterial side; venous side lower (line 738); varies with species size.
- Cannot do: the sensing mechanism is not described ("mechanotransduction" named as future work, lines 1505).
- Depends on: P35-3, P35-6.
- Place: lines 729-738.

## P35-9. Reynolds number across the tree: inertia-dominated to viscous-dominated (X-189)
- What it is: the ratio of inertial to viscous terms decides which effects matter; across the circulation it spans about
  six orders of magnitude, so large arteries are inertia-dominated and capillaries viscous (Stokes flow).
- Law: "Re=(ρV²/L)/(μV/L²)=ρVL/μ" (Eq. 14); for tubes "Re = ρVD/μ". Navier-Stokes Eqs. 10, 12; Re ≪ 1: inertial
  terms negligible ("Stokes flow"); Re ≫ 1: inertia dominant with viscous boundary layers.
- Sizes: canine, viscosity "3 cP", density "1.06 g/cm³"; Re "about 740 in the aorta" (diameter "about 1 cm", mean
  velocity "about 21 cm/s") to "8 × 10−4 in the capillaries" (diameter "about 8 μm", velocity "about 0.28 mm/s");
  "about six orders of magnitude"; human aorta "can reach the low thousands" (lines 740-745).
- Conditions: peak Re in pulsatile arteries "may greatly exceed" values based on mean velocity (line 744).
- Cannot do: none stated.
- Depends on: P35-6.
- Place: section "Reynolds number and turbulence" and lines 740-745; Eqs. 13-14; lines 427-452.

## P35-10. Wall stress from pressure: Law of Laplace, and wall thickness by vessel class (X-189)
- What it is: transmural pressure produces a circumferential tension in the wall; for a typical artery the dominant
  stress is that circumferential stress, not the radial pressure. Circumferential stress is about equal in arterial and
  venous vessels of the same diameter but falls strongly with decreasing diameter.
- Law: "T=rΔp" (Eq. 33, Law of Laplace); "σ=(r/h)Δp" (Eq. 34); thin-wall distension "Δr/r=3Δp r/(4Eh)" (Eq. 35);
  thick-wall: "ri−Ri=3Δp ro² ri/(2E(ro²−ri²))" (Eq. 42), "E=3Δp ri² ro/(2(ro−Ro)(ro²−ri²))" (Eq. 43), stresses Eq. 44
  (axial tensile stress if length is held fixed).
- Sizes: "In the arteries h/r is in the range 0.1 to 0.2, whereas veins ... 0.02 to 0.05"; "In capillaries, h/r is
  almost 0.5" (lines 800-802).
- Conditions: thin-wall when h ≪ r; Eqs. 35-44 assume small strain, isotropic, incompressible, tethered wall, a
  stress-free reference state (lines 794, 807-810); real arteries depart from all of these (lines 872-873).
- Cannot do: nonlinear, anisotropic, residual stress (P35-11).
- Depends on: none.
- Place: sections "Thin-wall theory" and "Thick-wall theory", Eqs. 33-44; lines 768-868.

## P35-11. The wall's real mechanics: collagen recruitment, anisotropy, residual stress from adaptation, viscoelasticity (X-189)
- What it is: (a) stress rises slowly then steeply with strain because elastin stretches smoothly while crimped collagen
  fibres, once straightened, stiffen the wall; (b) stiffness is higher along preferred fibre directions; (c) arteries
  cut open spring apart: residual strain, negative inside and positive outside, makes the loaded strain more uniform,
  interpreted as "processes of structural adaptation within the vessel wall lead to equalization of stresses and
  strains across the wall in the loaded state"; (d) pressure-diameter loops show energy dissipated each pulse
  (viscoelastic; Kelvin-Voigt model adequate).
- Law: "roughly exponential dependence on strain" (line 876); incremental Young's modulus = slope of stress-strain;
  strain from pressurisation "declines with the inverse square of radial position r" (Eq. 36, line 896).
- Sizes: elastin stretches "to more than twice its unstressed length" (line 877); diastole-to-systole diameter change
  "typically about 9%, with a range from about 6 to 12%" (line 885).
- Conditions: incremental-modulus linearisation holds for small deformations; may fail over the cardiac cycle "because
  the strains are too large" (lines 883-884).
- Cannot do: Kelvin-Voigt gives a single relaxation time; observations show more than one (lines 527-529).
- Depends on: P35-10.
- Place: section "Other factors affecting arterial compliance"; lines 870-904; and lines 518-529.

## P35-12. Windkessel: compliant large arteries turn intermittent ejection into steadier flow (X-189)
- What it is: the compliance of the aorta and large arteries stores blood in systole and releases it, giving "a more
  steady blood flow rate to the tissues than the sporadic ejection provided by the heart" (Hales 1733; Frank). Flow
  into the aorta = a part proportional to pressure (resistance) + a part proportional to dP/dt (compliance): a
  resistance and capacitance in parallel. It reproduces "the exponential decay of arterial pressure during diastole".
  Extended lumped models add inductances for acceleration and build tree-type circuits of the arterial system.
- Law: stated in words (R and C in parallel); no equation number.
- Sizes: none stated.
- Conditions: useful for the afterload on the heart and interactions with the heart or regulation (lines 938-946).
- Cannot do: lumped models "do not readily represent the effects of pulse-wave transmission and reflection in
  arteries, the nonlinear elastic characteristics of artery walls and nonlinear fluid dynamic effects" (lines 946-947).
- Depends on: P35-1.
- Place: section "Windkessel model for the aorta and large arteries"; lines 931-947.

## P35-13. Pulse wave propagation: speed set by wall stiffness over fluid inertia (X-189)
- What it is: in a compliant artery a pressure pulse travels as a wave: the leading edge's pressure gradient
  accelerates blood, more flow enters than leaves a segment, the segment expands, the pulse moves on. Waves can also
  run backwards (reflections). Speed depends "primarily on the ratio between the elastic stiffness of the wall and the
  inertia of the fluid".
- Law: mass "∂A/∂t+∂(Av)/∂x=0" (Eq. 45); momentum "∂v/∂t+v∂v/∂x+(1/ρ)∂p/∂x=0" (Eq. 46); linearised wave equation
  (Eq. 50); "p=f(x−ct)+g(x+ct)" (Eq. 51), "c=(a0/γρ)^1/2" with compliance "γ=2da/dp" (Eq. 49); tethered thin wall
  "c=(2Eh/(3a0ρ))^1/2" (Eq. 53); untethered Moens-Korteweg "c=(Eh/(2a0ρ))^1/2" (Eq. 54); they differ by "2/√3 = 1.155".
- Sizes: canine aorta "E = 4.8 × 10⁵ Pa, h/2a0 = 0.07 and ρ = 1060 kg/m³, giving c = 5.6 m/s"; human aorta "4–6 m/s";
  radial, femoral, iliac "7–9 m/s"; "approximate doubling of the wave speed between age 20 and old age"; systolic peak
  velocity "about 1 m/s" (lines 1013-1017, 1023).
- Conditions: linearisation assumes small variations and blood velocity small against wave speed (violated: 1 m/s vs
  4-6 m/s); neglects viscosity, viscoelasticity, nonlinear and anisotropic wall; nonlinear wall makes the wave faster
  at peak pressure, steepening the leading edge; taper amplifies the wave (lines 1019-1026). Wave speed depends equally
  on diameter and on pressure, so it is not a clean measure of stiffness (lines 1030-1032).
- Cannot do: the 1-D theory as given neglects viscosity and the no-slip condition (line 951-952).
- Depends on: P35-10, P35-11.
- Place: sections "Pulse propagation in arteries" and "One-dimensional theory"; Eqs. 45-54; lines 906-1032.

## P35-14. Wave reflection at branch points and impedance matching (X-189)
- What it is: at a bifurcation an incident wave splits into transmitted waves and a reflected wave depending on the
  impedances of parent and daughters. If the downstream admittances sum to the upstream admittance the junction is
  "matched": no reflection. If downstream admittance is less, the reflection has the incident wave's sign and the
  transmitted wave is larger; if more, the reflection is inverted and the transmitted wave smaller. A vessel whose
  admittance falls gradually (taper) reflects in a distributed way and the transmitted amplitude grows with distance:
  "pressure pulse amplification". Reflections returning to the aortic root are generated "in a spatially distributed
  manner along the aorta and do not have discrete sites of origin". With age, reflected waves arrive earlier (in
  systole), increasing the heart's afterload.
- Law: "pI(t)+pR(t)=p1(t)=p2(t)" (Eq. 55); "A0[vI−vR]=A1v1+A2v2" (Eq. 56); impedance "Z0 = ρc0/A0"; transmission and
  reflection coefficients Tw = 2Z0⁻¹/(Z0⁻¹+Z1⁻¹+Z2⁻¹), Rw = (Z0⁻¹−Z1⁻¹−Z2⁻¹)/(Z0⁻¹+Z1⁻¹+Z2⁻¹), "Tw − Rw = 1"
  (Eq. 60); matching criterion "Z0⁻¹ = Z1⁻¹ + Z2⁻¹", met e.g. if "c0 = c1 = c2 and the areas satisfy A0 = A1 + A2".
  Augmentation index = (peak pressure − pressure at inflection)/pulse pressure (lines 1109-1111).
- Sizes: none numeric; at the human aortoiliac bifurcation the reflection coefficient "varies from positive values in
  youth to negative values in old age" (lines 1084-1085).
- Conditions: "In general, however, this condition is not satisfied, and a reflected wave is generated" (line 1082).
  Amplification "strongest in young individuals and diminishes with age" (line 1094): a stiffer aorta matches distal
  impedances more closely.
- Cannot do: augmentation index "cannot be considered a direct measure of stiffness" because reflection sites are not
  well defined and contractility shapes the wave (lines 1111-1112).
- Depends on: P35-13.
- Place: section "Reflection of pulse waves and pulse pressure amplification", Eqs. 55-60, Figure 12; lines 1034-1112.

## P35-15. Windkessel behaviour arising from multiple reflections (X-189)
- What it is: a wave theory alone produces the Windkessel decay: the aorta in diastole as a segment closed upstream
  with a step (or gradual rise) in impedance downstream; multiple reflections inside it superpose into an approximately
  exponential pressure decay. A separate "reservoir" pressure need not be invoked.
- Law: none stated (described).
- Sizes: none stated.
- Conditions: persists when the abrupt impedance step is replaced by a gradual increase (line 1121).
- Cannot do: none stated.
- Depends on: P35-12, P35-14.
- Place: section "Relationship between wave theory and Windkessel theory"; lines 1114-1122.

## P35-16. Pulsatile flow: the Womersley number decides quasi-steady versus inertia-dominated (X-189)
- What it is: in oscillating flow the ratio of the time-derivative inertial term to the viscous term decides whether
  velocity and wall shear follow the pressure gradient in phase (quasi-steady, parabolic profiles) or lag it with
  blunted profiles and thin viscous boundary layers.
- Law: "α=a(ρω/μ)^1/2" (Eq. 63); exact solution with Bessel function J0 (Eq. 66). When α is large, interior velocity
  lags the pressure gradient "by π/2 (90°)" and wall shear stress "by π/4 (45°)" (lines 1179-1180).
- Sizes: human aorta diameter "2.7 cm", heart rate "60 bpm", viscosity "3 cP", density "1.06 g/cm³", ω = 2π s−1,
  "α ... = 20.1"; small artery "1.35 mm" gives "α ... = 1.006", quasi-steady (lines 1194-1200).
- Conditions: "strictly applicable to straight uniform rigid tubes" (line 1213). Coronary arteries: compression in
  systole impedes or reverses inflow, so coronary inflow is mainly in diastole (lines 1202-1204).
- Cannot do: curvature, non-uniformity, deformability (later sections).
- Depends on: P35-3.
- Place: section "Pulsatile flow in arteries", Eqs. 61-66, Figure 13; lines 1134-1214.

## P35-17. Entrance length: distance before the flow profile is fully developed (X-189)
- What it is: fluid entering a tube with uniform velocity develops a wall boundary layer whose thickness grows with
  distance; until it reaches the radius the profile is not Poiseuille and a larger pressure gradient is needed.
- Law: boundary layer thickness grows "approximately in proportion to the square root of distance"; "Le ~ 0.03 Re D"
  for "Re in the range of about 10 to 2000"; lower limit "about 0.65D" at very low Re; oscillatory estimate
  "Le = 3.4V/ω" (lines 1226, 1238-1244).
- Sizes: human aorta "D = 2.5 cm and Re = 2000, Le = 150 cm" (whole aorta within entry length); small arteries
  "diameters in the range of 1 mm, Re is of order 10–30" (fully developed); aorta oscillatory component, 60 bpm and
  "20 cm/s", "about 10 cm" (lines 1239-1246).
- Conditions: for pulsatile flow "the oscillatory component may be fully developed while the mean component remains
  subject to strong entrance effects" (lines 1246-1247).
- Cannot do: entrance length "less precisely defined under conditions of oscillatory flow" (line 1243).
- Depends on: P35-9, P35-16.
- Place: section "Entrance effects", Figure 14; lines 1216-1247.

## P35-18. Flow at curves and bifurcations: secondary flow, asymmetric profiles, separation (X-189)
- What it is: in a curve a cross-vessel pressure gradient drives a pair of vortices and pushes peak velocity to the
  outer wall (higher wall shear outside, lower inside). Helical aortic geometry plus ventricular swirl gives helical
  flow, which "may" reduce energy dissipation and make wall shear more uniform. At a bifurcation the fast core impinges
  on the flow divider: branch profiles are asymmetric, shear high near the divider and low on the opposite walls, where
  flow separation (recirculation, reversed wall shear) may occur. Atherosclerotic lesions "develop preferentially in
  regions of low or fluctuating shear stress" (line 1130).
- Law: none stated.
- Sizes: none stated.
- Conditions: separation depends "on the specific characteristics of the flow and the bifurcation geometry" (line 1264).
- Cannot do: none stated.
- Depends on: P35-9.
- Place: section "Flow in curved, helical and branching arteries", Figure 15; lines 1124-1132, 1249-1274.

## P35-19. Instability and turbulence thresholds (X-189)
- What it is: low Re gives stable laminar flow; at high Re disturbances grow. Jet-like flows (fast stream into slower
  wider region, e.g. through an orifice, a stenosed valve, downstream of a stenosis) become unstable at much lower Re.
- Law: none beyond Re.
- Sizes: long straight tube laminar "up to a Reynolds number of about 2400"; jet/orifice critical Re "in the range
  300–400" (lines 1279-1286).
- Conditions: geometry-dependent (above).
- Cannot do: none stated.
- Depends on: P35-9.
- Place: section "Flow instability and turbulence"; lines 1276-1287.

## P35-20. Venous return: valves, muscle pump, perforator veins and the "private circulation" (X-189)
- What it is: venous pressure and velocity are low; valves (leaflets that open for forward pressure difference and
  close for reverse) keep direction; cyclic leg-muscle contraction with valves pumps blood out of the limbs; breathing
  adds a pump. Superficial and deep leg veins are joined by perforator veins with valves directing flow superficial to
  deep. Failure of superficial valves alone need not impair return because perforators still drain; if perforator
  valves also fail, reflux makes a local loop ("private circulation", 1891), leading to varicose veins, edema, ulcers.
  Pulsatility is "largely damped out during passage through the microcirculation".
- Law: hydrostatic increase "about 0.8 mmHg per cm of height" (line 1300).
- Sizes: ankle to right atrium standing "80 to 100 mmHg" (line 1300).
- Conditions: consequences of valve failure "depend on the location of valves that are not competent" (line 1314).
- Cannot do: venous hemodynamics "has, however, remained comparatively neglected" (line 1497-1498).
- Depends on: P35-7.
- Place: section "Blood flow in veins"; lines 1289-1318.

## P35-21. Cell-free layer: red cells migrate from the wall; two-phase flow (X-189)
- What it is: deformable red cells migrate away from the wall; shear-induced dispersion pushes them back toward lower
  concentration (toward the wall); the balance sets the width of a cell-free or cell-depleted layer. A two-phase model:
  a high-viscosity core and a low-viscosity plasma layer give a blunted velocity profile.
- Law: Eq. 67 (piecewise parabolic profile with core viscosity μc, plasma μp, λ = 1 − δ/a).
- Sizes: none here (see P35-23).
- Conditions: holds where cell size is not negligible against diameter (microvessels).
- Cannot do: "the underlying mechanical processes remain incompletely understood" (lines 1333-1334).
- Depends on: P35-4.
- Place: section "Blood flow in the microcirculation", Eq. 67, Figure 16; lines 1320-1351.

## P35-22. Fåhraeus effect: tube hematocrit below discharge hematocrit (X-189)
- What it is: cells concentrate in the faster centre and so pass through faster than plasma; the hematocrit inside a
  narrow tube is lower than in the blood entering and leaving it.
- Law: "HT/HD=Vbulk/Vrbc" (Eq. 68); empirical "HT/HD=HD+(1−HD)·(1+1.7·e^(−0.35D)−0.6·e^(−0.01D))", D in μm (Eq. 69).
- Sizes: ratio near one at "near 3 μm (the minimum that allows passage of intact red blood cells)", minimum at "about
  13 μm", minimum value "about 0.72 for a discharge hematocrit of 0.45" (lines 1368-1369).
- Conditions: glass tubes (in vitro) for Eq. 69.
- Cannot do: none stated.
- Depends on: P35-21.
- Place: section "Hematocrit reduction: The Fåhraeus effect"; lines 1353-1369.

## P35-23. Fåhraeus-Lindqvist effect: apparent viscosity depends on diameter; higher in vivo (X-189)
- What it is: in tubes under about 300 μm the apparent viscosity of blood falls as diameter falls, because the
  cell-free layer lowers viscosity where shear and energy dissipation are highest; near 3 μm it rises steeply as cells
  fit tightly. In vivo, apparent viscosity in vessels of 30 μm or less is much higher than in glass, mainly because of
  an endothelial surface layer (glycocalyx) on the vessel wall.
- Law: "μapp=(π/128)ΔpD⁴/(LQ)" (Eq. 70); in vitro μrel Eqs. 71-73 ("μ45=220·exp(−1.3D)+3.2−2.44·exp(−0.06D^0.645)");
  two-phase "μrel=1/(1−λ⁴(1−μp/μc))" (Eq. 74); in vivo Eq. 75 with factor (D/(D−1.1))² and
  "μ45=6·exp(−0.085D)+3.2−2.44·exp(−0.06D^0.645)" (Eq. 76).
- Sizes: decrease below "about 300 μm"; steep rise "near about 3 μm"; good fit for diameters "30 μm and above" with
  "δ = 1.8 μm and μc/μp=3"; in vivo higher for "diameter 30 μm or less"; endothelial surface layer "widths of the
  order of 1 μm" (lines 1380-1439).
- Conditions: Eqs. 71-73 from glass-tube experiments; Eqs. 75-76 deduced from rat mesentery networks.
- Cannot do: direct in vivo measurement "technically difficult" (line 1422).
- Depends on: P35-21.
- Place: sections "Apparent viscosity in glass tubes" and "Apparent viscosity in vivo", Eqs. 70-76, Figure 17;
  lines 1371-1441.

## P35-24. Phase separation at diverging bifurcations: the low-flow branch gets fewer cells (X-189)
- What it is: at a microvascular bifurcation the split of red cells is not proportional to the split of flow. A
  low-flow branch draws mainly from the cell-poor periphery of the parent stream and receives lower hematocrit; the
  high-flow branch receives higher. Below a minimum flow fraction a branch receives no cells. For a given flow split
  the smaller-diameter branch receives higher hematocrit (it draws less from the periphery).
- Law: "logit FQE=A+B logit[(FQB−X0)/(1−X0)]" (Eq. 77); "A=−13.29[(Dα²/Dβ²−1)/(Dα²/Dβ²+1)](1−HD)/DF" (Eq. 78);
  "B=1+6.98(1−HD)/DF" (Eq. 79); "X0=0.964(1−HD)/DF" (Eq. 80).
- Sizes: with HD = 0.4: symmetric bifurcation, parent 20 μm, "X0 = 0.029"; parent 10 μm with branches 7 and 9 μm,
  "X0 = 0.058" (lines 1469-1472).
- Conditions: empirical, from the rat mesentery; modified (ref. 79) to give reasonable results at extreme hematocrit
  and diameter (lines 1449-1450).
- Cannot do: none stated.
- Depends on: P35-21.
- Place: section "Phase separation effect in bifurcations", Eqs. 77-80, Figure 18; lines 1443-1483.

## P35-25. Network heterogeneity, and active processes that compensate for it (X-189)
- What it is: with segment resistance and bifurcation hematocrit rules, flow in microvessel networks can be computed;
  all variables (hematocrit, velocity, flow, pressure, wall shear) are "highly heterogeneous", a consequence of
  structural heterogeneity that is "an inevitable consequence of the geometrical constraints and stochastic mechanisms
  involved in the growth". "Active biological processes of angiogenesis, structural adaptation and acute flow
  regulation must compensate for this inherent heterogeneity, in order to achieve adequate and efficient transport".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: the review does not discuss these biological processes "in depth" (lines 191-192); future research named
  on hemodynamic forces in vasculogenesis, angiogenesis, remodeling and regulation (lines 1500-1505).
- Depends on: P35-1, P35-23, P35-24.
- Place: section "Hemodynamics of microvascular networks" and "Conclusion"; lines 1485-1507.

## P35-26. Continuum description: stress, constitutive equations and the Navier-Stokes equations (X-189)
- What it is: forces in blood and walls are described by the stress tensor; a constitutive equation for each material
  (fluid: stress from rate of deformation; solid: stress from strain) combined with Newton's law per unit volume gives
  the governing partial differential equations. The inertial nonlinearity "complicates the solution"; terms may be
  dropped by order-of-magnitude argument.
- Law: "Ti=Σj σij nj" (Eq. 5); "ρai=Σj ∂σij/∂xj+Fi" (Eq. 7); Newtonian "σij=−pδij+μ(∂vi/∂xj+∂vj/∂xi)" (Eq. 11);
  Navier-Stokes Eqs. 10, 12; Hookean solid Eqs. 17-19; incompressible solid Poisson ratio 1/2 (Eqs. 20-21).
- Sizes: units "dyn/cm², N/m² (i.e. Pa, Pascal), mmHg and cmH2O" (line 339).
- Conditions: Cauchy small-strain tensor valid when strain components are "much less than 1" (line 479); vessel walls
  are "strongly anisotropic ... highly nonlinear", so Hookean model "may not be adequate" (lines 518-520).
- Cannot do: other stress measures (Piola-Kirchhoff) "not discussed here" (line 338).
- Depends on: none.
- Place: sections "Basic concepts of continuum mechanics" to "Constitutive equation for a solid"; Eqs. 5-21;
  lines 278-533.

---

# X-186. Pries and Secomb 2014, "Making Microvascular Networks Work: Angiogenesis, Remodeling, and Pruning", Physiology 29:446-455 (pries-secomb-physiology)

A review built on the authors' own theoretical models (lines 47-65). It does not review the molecular and cellular
reactions of angiogenesis (lines 59-60), nor tip cells and guidance molecules (lines 235-236). Plain copy: 847 lines;
lines 1-362 are the text and footnote, lines 363-847 the reference list (read through; no mechanism).

## P35-27. The diffusion distance of oxygen sets how close capillaries must be (X-186 pries-secomb-physiology)
- What it is: diffusion is effective only over short distances and oxygen is poorly soluble in tissue, so oxygenated
  blood must come within a maximum distance of every cell: a fine mesh of capillaries with a very large exchange area.
  Other small solutes (e.g. glucose) diffuse further, so oxygen is "the primary consideration".
- Law: "dt=(2DαP/M0)^1/2" (line 75); concentration "c = αP" (line 72). Footnote: diffusion goes only down the
  partial-pressure gradient of oxygen even in heterogeneous media (lines 357-361).
- Sizes: solubility α "about 3 × 10−5 cm3O2·cm−3·Torr−1"; tissue P "30 Torr" gives c "∼0.001 cm3O2/cm3 or 45 μM";
  diffusivity D "∼1.5 × 10−5 cm2/s"; consumption "between 0.01 and 0.3 cm3O2·cm−3·min−1"; blood P "between 30 and
  100 Torr"; resulting distance "∼20–200 μm" (lines 71-78).
- Conditions: "simple one-dimensional analysis" (line 72).
- Cannot do: none stated.
- Depends on: none.
- Place: section "Vascular Networks and Physical Principles of Mass Transport", Figure 1; lines 67-94, 357-361.

## P35-28. The pumping cost of convection, and why a hierarchy of diameters is needed (X-186)
- What it is: convection needs an energy-consuming pump. For parallel tubes at a fixed total fluid volume, making tubes
  narrower to gain number and exchange surface raises the pumping power as 1/d². So many narrow tubes are an
  inefficient way to convect; long-distance convection is done cheaply by a few wide vessels, and "a hierarchical
  structure of branching vessels with widely varying diameters is then needed to connect these large vessels with the
  capillaries".
- Law: "E=QΔP=128μ/(Nπd⁴)·LQ²" for N parallel tubes of diameter d and length L (line 101); power "in proportion to
  1/d²" at given total volume (line 104).
- Sizes: none stated.
- Conditions: Poiseuille flow in parallel cylindrical tubes; fixed total intravascular volume.
- Cannot do: none stated.
- Depends on: P35-3 (X-189, Poiseuille).
- Place: lines 96-106.

## P35-29. Murray's minimum-work law, and how real networks deviate from it (X-186)
- What it is: for branching trees, minimising "work" = viscous dissipation + a term proportional to total blood volume
  gives diameters that change through the branching generations so that flow goes as diameter cubed, which is the same
  as keeping wall shear stress equal throughout the tree. Real networks deviate from "Murray's law".
- Law: flow "proportional to the cube of diameter ... equivalent to maintaining the same level of wall shear stress
  throughout the vascular tree" (lines 108-110); restated at lines 184-185: energy to pump through a network at given
  blood volume is minimised "if flow is proportional to diameter cubed in each segment or the wall shear stress is
  held to a fixed level (neglecting variations in blood viscosity)".
- Sizes: deviations are "systematic, e.g., arterial shear stress is higher than venous shear stress, and stochastic,
  e.g., capillary shear stress exhibits a coefficient of variation of >1" (lines 110-111).
- Conditions: neglects viscosity variation (line 185).
- Cannot do: does not describe real networks exactly (lines 110-111).
- Depends on: P35-28.
- Place: lines 108-111, 184-185.

## P35-30. Neither mesh nor symmetric tree: diffusion and convection must coexist in one network (X-186)
- What it is: a capillary mesh gives short, uniform diffusion distances but high flow resistance and an oxygen gradient
  along the flow; a symmetric tree gives low resistance but exchange only in a narrow band around the capillaries. Real
  networks must supply tissue both near and far from the feeding and draining vessels, which "necessarily leads to
  heterogeneous and more complex network structures": a pattern-formation problem "to minimize both diffusion
  distances and energy consumption".
- Law: none stated.
- Sizes: the microcirculation "includes a vast number of segments (>10⁹)" (line 137).
- Conditions: the paths of major arteries and veins are "individually preprogrammed during development"; this "does
  not apply to the microcirculation", which changes continuously with growth, exercise, atrophy, estrus cycle, wound
  healing (lines 136-138).
- Cannot do: none stated.
- Depends on: P35-27, P35-28.
- Place: section "Vascular Network Structures", Figure 2; lines 113-139.

## P35-31. Angioadaptation: vasculogenesis, angiogenesis, remodeling and pruning as one process (X-186)
- What it is: a primary capillary plexus forms by vasculogenesis; vessels are added by angiogenesis (sprouting or
  splitting, "intussusception"); the networks undergo pruning and remodeling in maturation. "Angioadaptation" names the
  combined action of angiogenesis, remodeling and pruning. Sequence in Figure 3A: underperfused region; sprouting gives
  a disordered mesh; remodeling gives "an orderly progression of segment diameters along flow pathways" while
  "redundant segments shrink in diameter"; pruning of redundant segments gives the mature structure.
- Law: none stated.
- Sizes: none stated.
- Conditions: "under normal conditions" leads to functional and efficient networks (line 145).
- Cannot do: none stated.
- Depends on: none.
- Place: section "Angioadaptation: Angiogenesis, Remodeling and Pruning", Figure 3; lines 141-162.

## P35-32. Structure emerges from each segment's response to its local stimuli (generic rules) (X-186)
- What it is: because of the huge number of vessels and changing demand, behaviour "cannot be predetermined for every
  individual vessel". Hypothesis: "all vessels are capable of structural responses ... to several types of stimulus
  and ... the actual behavior of each segment is dictated by the mechanical and biological stimuli that it receives",
  so "organized network structures emerge as the result of the more or less autonomous behavior of many individual
  vessels". Contrasted with an "engineering" solution (e.g. a heat exchanger) "in which a predetermined and often
  highly symmetrical structure is designed to meet specified criteria"; here "an inherently heterogeneous and
  asymmetrical structure is continually refined in response to several locally acting feedback mechanisms, such that
  it self-organizes into an adequate and efficient structure".
- Law: none stated (stated as hypothesis).
- Sizes: evidence back to John Hunter, reindeer antler, 1787 (line 165).
- Conditions: only a computational model "can test whether a given set of hypothesized vascular behaviors and responses
  is capable of generating the expected network structures" (lines 174-175); biological or genetic approaches show a
  response exists and blocking it alters structure.
- Cannot do: "the model is not necessarily complete: other mechanisms not included in the model may be relevant or even
  essential" (lines 339-341).
- Depends on: P35-33 to P35-36.
- Place: lines 164-176, 327-345.

## P35-33. Response to wall shear stress: enlarges high-flow vessels, enforces Murray, but alone destabilises parallel paths (X-186)
- What it is: vessels with high wall shear stress enlarge; this enforces the minimum-energy condition, with diameters
  decreasing from proximal to distal in arterial and venous trees; in a new mesh it gives larger diameters in vessels
  with higher flow. "However, such a response, acting alone, causes instability of parallel flow pathways."
- Law: none stated beyond Murray's condition (P35-29). Flow distribution "highly sensitive to vessel diameters" by the
  fourth power of Poiseuille's law (line 182).
- Sizes: none stated.
- Conditions: simulations "established a minimal set of structural responses needed to achieve efficient and realistic
  flow distribution" (lines 182-183): shear, metabolic, pressure, conducted/convected information.
- Cannot do: alone, unstable (line 187).
- Depends on: P35-29.
- Place: lines 182-187, Figure 3C panel 2 (lines 159-160).

## P35-34. Metabolic (hypoxia) response stabilises the network (X-186)
- What it is: "a local metabolic response is needed, such that segments subjected to hypoxia experience a growth
  stimulus"; it "stabilizes network by maintaining segments that are needed to supply metabolic needs".
- Law: none stated.
- Sizes: none stated.
- Conditions: needed "to stabilize the network" against the shear response's instability (line 187).
- Cannot do: local signals alone cannot avoid functional shunting (P35-36).
- Depends on: P35-33.
- Place: lines 159-160, 187.

## P35-35. Response to transmural pressure gives arterio-venous asymmetry (X-186)
- What it is: "The reaction to transmural pressure ensures arterio-venous asymmetry, with smaller diameters, and higher
  flow resistance and shear stress on the arterial side, and low average capillary pressure"; venules end larger than
  corresponding arterioles.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P35-33.
- Place: lines 160-161, 188-189.

## P35-36. Functional shunting, and its prevention by conducted (upstream) and convected (downstream) signals (X-186)
- What it is: tissue near and far from the main vessels needs both short and long pathways from arteriole to venule. A
  short pathway has a very high pressure drop per length and so very high wall shear stress, while its oxygen and
  metabolic environment match the feeding arteriole's; responses to local signals alone "would therefore favor growth
  in the short pathway, generating a functional arterio-venous (A-V) shunt" at the expense of long pathways. Required:
  information transfer upstream along arterioles (signalling how many capillaries an arteriole supplies) and downstream
  along venules. Downstream: convection of metabolites with the blood. Upstream (hypothesis): electrical signals
  conducted along the vessel wall through connexin gap junctions; the feeding arteriole, not the shunt arteriole,
  receives "a strong conducted signal transmitted from the high number of supplied capillaries", keeping its diameter
  large and resistance low.
- Law: none stated.
- Sizes: "the length constant of the conducted signal should be above 2 mm" (model; line 219); connexin subtypes "Cx37,
  Cx40, Cx43, and Cx45" (line 224).
- Conditions: simulations "with reduced conducted responses show more heterogeneous tissue perfusion, more generation of
  functional shunts, and increased tissue hypoxia" (lines 218-219); low attenuation found "in some experimental
  investigations" (line 220).
- Cannot do: "Conclusive experimental evidence for this hypothesis has not so far been obtained" (line 222); Cx40
  knockout impaired conducted dilation without structural defects; knocking out two or more connexins is often severe
  or lethal; redundancy limits interpretation of negative results; experiments addressed tone, not structure; a direct
  test needs long-term adaptation with complete blockade of conduction (lines 222-229). "Upstream information transfer
  is not so simply explained" (line 201).
- Depends on: P35-33, P35-34.
- Place: lines 189-229, Figure 4 (lines 203-215).

## P35-37. Sprouting angiogenesis driven by hypoxia: growth factor above a threshold, random sprouts, connection (X-186)
- What it is: in the integrated model, flow and tissue oxygen are computed for the current network; a growth factor
  (e.g. VEGF) is generated in hypoxic regions and diffuses; where it exceeds a threshold, existing vessels form sprouts
  "at randomly chosen locations, which elongate with randomized directions at each time increment"; a growing sprout
  carries no flow, so it is not remodelled but sustained by the local growth factor; on contact with another sprout or
  vessel it carries flow and remodeling and pruning begin. "The capillary network structure is automatically 'tuned'
  to provide adequate oxygen supply."
- Law: threshold rule on growth-factor level (stated in words).
- Sizes: none stated here (time points in P35-38).
- Conditions: none stated.
- Cannot do: cellular and molecular processes of sprouting "will not be discussed here" (lines 235-236).
- Depends on: P35-27.
- Place: lines 154-158 (Figure 3B), 231-239, 263-264.

## P35-38. Simulation of angioadaptation from a skeleton network: result and match to observation (X-186)
- What it is: starting from an observed rat-mesentery network reduced to a skeleton, hypoxia-driven sprouting forms a
  disordered network; with remodeling and pruning "redundant segments drop out, and a more streamlined and stable
  structure emerges"; the simulated network shows "almost identical characteristics" to the observed one in
  distributions of tissue oxygen and distances to the nearest vessel. Stated as demonstrating the set of responses "is
  sufficient to generate networks meeting the physical requirements for mass transport".
- Law: none stated.
- Sizes: "at 15 days" unconnected and connected sprouts; "at 25 days" most tissue oxygenated, some hypoxia; "at 75
  days" stabilised, nearly all points supplied, redundant vessels pruned (lines 249-251). Two-dimensional simulations
  (line 247).
- Conditions: two-dimensional; one mesenteric region.
- Cannot do: the model "is not necessarily complete" (line 340).
- Depends on: P35-33 to P35-37, P35-39.
- Place: Figure 5 legend and text; lines 241-259.

## P35-39. Pruning by feedback: positive loop removes redundant vessels, negative loops keep needed ones (X-186)
- What it is: "If the shrinking of a given vessel leads neither to local hypoxia nor to increased wall shear stress,
  then it receives no increasing growth stimulus and continues to shrink, eventually being pruned." This happens if the
  local oxygen needs "can be met by other nearby vessels" and the vessel "is not the unique flow source to other
  necessary segments"; then "a positive feedback loop is set up, in which a decrease in diameter leads to a decrease in
  wall shear stress and further shrinkage". Shrinkage of a vessel needed for diffusion gives hypoxia (metabolic growth
  stimulus); of a vessel needed for convection gives higher wall shear (growth stimulus): "In each case, the resulting
  negative feedback loop stabilizes vessel diameter." Pruned vessels "typically ... have low shear stress and moderate
  or high oxygen levels and therefore receive a negative net growth stimulus".
- Law: none stated (feedback loops stated in words).
- Sizes: none stated.
- Conditions: the two conditions for pruning above (lines 267-268).
- Cannot do: none stated.
- Depends on: P35-33, P35-34.
- Place: lines 191-192, 266-271.

## P35-40. Angiogenesis, remodeling and pruning run in parallel; overabundant sprouting is necessary (X-186)
- What it is: the three processes overlap in time, peaks "slightly shifted relative to each other in the expected
  sequence". Stochastic angiogenesis "inevitably gives rise to some vessels that are redundant", so "overabundant
  generation of new vessels is necessary so that the eventual network has adequate density"; overshoot is typical e.g.
  in wound healing. "Their functional regulation and consequences cannot be adequately understood if they are
  considered separately."
- Law: none stated.
- Sizes: none stated (Figure 6A indices not in text).
- Conditions: model prediction; "merit further experimental investigation" (lines 341-342).
- Cannot do: none stated.
- Depends on: P35-37, P35-39.
- Place: lines 273-289 (Figure 6).

## P35-41. Vessel type is not predetermined; it emerges from position and flow (X-186)
- What it is: "vessel type is not predetermined according to this model but rather emerges from the localization in the
  network and the resulting hemodynamic and topological conditions"; capillaries can become conductance vessels "and
  vice versa"; redistributed flow directions can turn venous into arterial type; "flow conditions can thus determine
  vascular identity".
- Law: none stated.
- Sizes: none stated.
- Conditions: within the developing network (line 292).
- Cannot do: none stated.
- Depends on: P35-33.
- Place: lines 291-293.

## P35-42. Response to changed demand, with hysteresis; continuous low-level fluctuation (X-186)
- What it is: a sustained rise in oxygen demand gives hypoxia, predicted to stimulate outward remodeling of existing
  vessels and more convective delivery; if density is insufficient for diffusion, persistent hypoxia stimulates
  angiogenesis, with "an overshoot in vascular density followed by a phase of pruning and remodeling". A fall in demand
  gives inward remodeling and pruning. "This system exhibits hysteresis: the increase in vascular density generated
  during a period of higher demand is only partially reversed if demand returns to its former level." Without changes
  in demand, simulations show occasional small hypoxic areas that may trigger angiogenesis and reorganisation; such
  "low-level fluctuations may be significant in allowing the network to adjust to slow changes in functional demands".
- Law: none stated.
- Sizes: endothelial cell turnover time "in the range of ∼30–300 days" under steady state (line 307).
- Conditions: predictions of the model (line 302).
- Cannot do: none stated.
- Depends on: P35-37 to P35-40.
- Place: section "Angioadaptation in Health and Disease"; lines 295-308.

## P35-43. Disordered networks in disease: excess angiogenesis with weak remodeling and pruning; lost conduction (X-186)
- What it is: tumour microvasculature is tortuous and disorganised and often hypoxic even with high vascular volume and
  perfusion; analysis suggests the poor oxygenation "may result from functional shunting ... as a consequence of
  impaired conducted responses" (VEGF elevated in tumours disrupts wall integrity and gap junctions). Dense, disordered
  networks are interpreted "as the result of excessive angiogenesis combined with weak or defective remodeling and
  pruning"; VEGF overexpression raises vessel density but not perfusion. Anti-VEGF therapy "can restore the balance
  between angiogenesis and remodeling/pruning" ("vascular normalization"). Introduction: "high vascularity does not
  guarantee adequate and efficient vascular beds"; enough vessels is "a necessary condition ... not a sufficient
  condition" (lines 60-62). Diabetes: reduced Cx43 related to retinal lesions (with caution: endothelium expresses
  mainly Cx37 and Cx40). Aging: conducted responses along arterioles significantly weaker in mouse skeletal muscle;
  cause not established.
- Law: none stated.
- Sizes: none stated.
- Conditions: "In many situations, including tumors, diabetes, and aging, reduced information transfer via conducted
  responses along vessel walls is probably an important factor" (lines 342-344).
- Cannot do: diabetic Cx43 finding "has to be interpreted with caution" (line 323); aging cause "has not been
  established" (line 324).
- Depends on: P35-36, P35-40.
- Place: lines 59-64, 310-325, 342-344.

---

# X-188. Savage, Deeds, Fontana 2008, "Sizing up allometric scaling theory", PLoS Comput Biol 4:e1000171 (savage-deeds-fontana-2008)

A paper that sets out the eight assumptions of the West-Brown-Enquist (WBE) model of the mammalian cardiovascular
network, derives finite-size corrections to its 3/4 exponent, varies some assumptions, and compares with data
(lines 206-218, 296-302). Plain copy: 1586 lines; text lines 206-1100, references 1116-1370, supplementary legends
repeated 1371-1433, page furniture after. **The displayed equations (Eqs. 1-23) are images in the original page and
are absent from the plain copy** (checked in `orig.html`: each is an `<img>`; no MathML or alt text). Laws below are
given only as far as the text states them in words or inline; nothing is supplied from outside the text.

## P35-44. Quarter-power scaling of rates and times with body mass (Kleiber's law) (X-188 savage-deeds-fontana-2008)
- What it is: whole-organism metabolic rate B scales with body mass M as a power law; many other rates and times scale
  with simple multiples of 1/4; metabolic rate "seems to be the most fundamental" as the rate of taking up and
  transforming energy and materials.
- Law: Eq. 1 (image) with normalisation constant B0 and exponent α, "typically measured to be very close to 3/4";
  "α = 3/4 is known as Kleiber's Law" (lines 232-238). Mass-specific metabolic, heart, respiratory and ontogenetic growth
  rates "scale as M^−1/4"; blood circulation time, development time, lifespan "close to M^1/4" (lines 240-242).
- Sizes: maximal metabolic rate exponent "0.88" (line 254; contested, line 255).
- Conditions: also seen in ecology and evolution (line 243). Taxa with exponents above or below 3/4 and small mammals
  deviate (lines 252-254).
- Cannot do: none stated.
- Depends on: none.
- Place: section "Introduction"; lines 230-256.

## P35-45. The distribution network determines the scaling (WBE Assumption 1) (X-188)
- What it is: the vascular system ties to metabolic rate (flow and number of capillaries bound the supply rate to
  cells) and to body volume (its terminal points must service the whole body), so the metabolic rate-mass relation
  "must be constrained - and WBE assume it is dominated - by the structural and flow properties of the cardiovascular
  system". "WBE framework" = explaining scaling through resource distribution networks; "WBE model" = an instance with
  particular geometry and hydrodynamics parameters; "canonical WBE model" = original parameters "N̅ = 24 and n = 2".
- Law: none (assumption).
- Sizes: none stated.
- Conditions: "Assumption 1 could be true even if other assumptions of WBE are false"; even if the network does not
  drive the allometry, it "must be consistent with the observed scaling" (lines 319-321).
- Cannot do: problems with any given model "do not invalidate the importance of considering resource distribution
  networks" (lines 444-446).
- Depends on: none.
- Place: lines 268-270, 313-321, 441-446.

## P35-46. The averaged network: hierarchical levels, identical vessels within a level, constant branching ratio (WBE Assumptions 2-4) (X-188)
- What it is: the network is labelled in levels from the heart (level 0) to the capillaries (level N); all vessels at a
  level have the same radius, length and flow; each vessel branches into n daughters at every level. The model is an
  "averaged network": parameters are averages over the variation in any real instance.
- Law: "Nk = n^k"; "n = Nk/Nk−1" (lines 349-352).
- Sizes: n = 2 in Figure 1 and as "the most commonly observed branching ratio for the arterial system of mammals"
  (line 620).
- Conditions: "This assumption is not exactly true", e.g. fewer levels from heart to coronary capillaries than to the
  foot (lines 326-327); Assumption 3 "not strictly true" (line 344). n does not affect the leading-order (infinite-size)
  scaling but "slightly" affects finite-size corrections (lines 353-354). Deviations from Assumptions 3-4 "were not
  believed to have much effect", based on Turcotte's numerical work on side branchings (lines 357-358).
- Cannot do: "The impact of parameter heterogenity on the scaling exponent is very difficult to determine analytically"
  (lines 310-311). The original WBE claim that constant n follows from energy minimisation "is incorrect because there
  are not enough Lagrange constraints to determine this additional ratio" (lines 355-356).
- Depends on: none.
- Place: section "Assumptions of the WBE Model", Assumptions 2-4, Figure 1; lines 306-358.

## P35-47. Space filling: service volumes of every level sum to the whole tissue volume (WBE Assumption 5) (X-188)
- What it is: the network "must feed (though not necessarily touch) every cell". A capillary feeds a service volume
  vN; all service volumes sum to the living-tissue volume; the same holds at each level above. Taking service volume
  as varying with the cube of vessel length (a sphere of diameter lk or a cube of side lk) gives a scale-free ratio of
  lengths between levels.
- Law: "V_tot = N_cap v_N"; "NN vN = NN−1 vN−1 = … = N0 v0" (lines 365-381); the scale-free length ratio γ = lk+1/lk is
  Eq. 2 (image; not in the plain copy; γ named at lines 336, 1030).
- Sizes: none stated.
- Conditions: "becomes less realistic for small values of k, i.e. near the heart" (line 388).
- Cannot do: "a precise meaning that is not easily conveyed by this terminology" (line 363).
- Depends on: P35-46.
- Place: Assumption 5; lines 360-390.

## P35-48. Minimised energy loss sets the radius ratio: area-preserving (reflection) for large vessels, area-increasing (dissipation) for small (WBE Assumption 6) (X-188)
- What it is: the work to pump blood is taken as minimised by natural selection. Two losses: viscous dissipation
  (dominant in small vessels: high surface-to-volume ratio) and pulse reflection at branch points (potentially
  dominant in large, pulsatile arteries). Reflection "can be entirely eliminated" by impedance matching; dissipation
  "can be minimized but never eliminated". Minimising dissipation gives a cube law for radii: total cross-section rises
  at branchings and blood slows ("area-increasing", β<). Minimising reflection in large vessels gives a square law:
  area preserved and velocity constant across the branching ("area-preserving", β>); in small vessels minimising
  reflection also gives the cube law. The network is taken as self-similar in each of two regions, with the switch at
  a fixed number of levels N̅ above the capillaries, i.e. at a fixed radius. Assumption 6 is also used to prove that
  total blood volume is proportional to body mass.
- Law: Eqs. 3 and 4 (images). Stated values: "βk = n^−1/3 = 2^−1/3 = 0.794" (area-increasing) and "βk = n^−1/2 =
  2^−1/2 = 0.707" (area-preserving) (Figure S3, lines 1076-1079); reflection coefficient "|R|² = |(1−nZk/Zk+1)/(1+nZk/
  Zk+1)|²", zero at "β = 0.707≈2^−1/2" (Figure S2, lines 1060-1067). Dissipation objective term "l/(n^k r⁴)+λ̃ n^k r² l"
  with "λ̃ = 2/(n^2k r⁶) = 1/512≈0.00195" for l = 1, r = 1, k = 5 (Figure S1, lines 1045-1054).
- Sizes: Figure S2: kinematic viscosity "2.57×10−6 s/m²", n = 2, frequency "1 Hz", parent radius "1.5 cm"; Figure S3:
  rcap "8 µm", ω0 "1.17 s−1", the transition "begins at rk≈1 cm and is completed by rk≈1 mm" (lines 1063-1079).
- Conditions: "The ratio of radii in a real system probably changes continuously"; empirical data "provide some
  support" for two regions but the transition is "quite difficult to determine" (lines 418-420). A switch in branching
  form "does not necessarily coincide" with a switch from impedance matching to dissipation minimisation, "because
  impedance matching alone already implies a transition" (lines 422-424).
- Cannot do: Figure S1: other λ̃ values give no minimum at r = 1, "indicating that either they are not evolutionarily
  optimized or that the objective function constructed by WBE is incorrect" (lines 1053-1054).
- Depends on: P35-46.
- Place: Assumption 6; lines 392-425; Figures S1-S3, lines 1045-1083.

## P35-49. Invariant terminal units: capillaries the same in every species, and the only exchange surface (WBE Assumptions 7-8) (X-188)
- What it is: capillary flow, length, radius, hematocrit and other traits are independent of body size; this "sets the
  scale across organisms" (capillaries as building blocks that stay constant as organisms scale up). All resource
  transfer happens at the capillaries; each capillary enables a fixed metabolic contribution Bcap, so B = Ncap·Bcap.
- Law: "B = Ncap Bcap, or simply B∝Ncap" (lines 496-499).
- Sizes: none numeric; "a large amount of empirical data for mammals shows no systematic trend of capillary size or red
  blood cell size with body size" (lines 431-432); red cell diameter "closely matches capillary diameter" (line 438).
- Conditions: for oxygen the assumption "is well founded" (line 436).
- Cannot do: none stated.
- Depends on: none.
- Place: Assumptions 7-8; lines 427-439, 492-499.

## P35-50. The 3/4 exponent holds only for an infinitely large network (X-188)
- What it is: blood volume is the sum of vessel volumes over all levels; using the ratios between levels it is
  expressed in capillary volume and capillary number (Eqs. 5-11); with B∝Ncap and M∝Vblood this gives the exact
  relation (Eq. 12), which is not a pure power law but "a curvilinear graph of ln B versus ln M"; only as N → ∞ does
  it become B ∝ M^3/4 (Eq. 13). A straight-line fit to the curve "will therefore not produce an exact value of 3/4".
  The model "actually predicts variation in scaling exponents due to finite-size terms whose magnitude depends on the
  absolute range of body masses".
- Law: Eqs. 5-14 (images). In words: Vblood linked to Ncap by Eq. 10 with two constants C0, C1 "constant with respect
  to body mass" (lines 484-490); Eq. 13 holds "approximately ... as long as" the correction term is small (Eq. 14).
- Sizes: venous factor of 2 ignored (line 456).
- Conditions: the approximation is less accurate for smaller organisms (line 518); deviations matter more for small
  fish or plants (not analysed, lines 521-522).
- Cannot do: "we do not perform such an analysis here" for small fish or plants (line 522).
- Depends on: P35-46 to P35-49.
- Place: section "Derivation of the 3/4 Scaling Exponent"; lines 448-526.

## P35-51. Finite-size correction, area-preserving network only: fitted exponent below 3/4, small and fast-vanishing (X-188)
- What it is: with only area-preserving branching (N̅ = 0) the log-log curve of Ncap against Vblood approaches slope
  3/4 for large networks and "bend[s] up and away" as networks get smaller; a straight-line fit gives an exponent
  below 3/4; the tangent becomes shallower as Ncap decreases.
- Law: "|C1|/|C0| = n^−1/3" (lines 544-546); Eqs. 15-17 (images). Group exponent approximated by total change in ln
  Ncap over total change in ln Vblood between smallest and largest organism (lines 591-595). Levels between largest and
  smallest: "NL–NS≈3 ln (ML/MS)/4 ln(n)" (line 620).
- Sizes: mammal mass range "eight orders of magnitude in going from a shrew to a whale", "ln(Vblood,L/Vblood,S)≈8 ln
  10" (lines 602-603); example groups "N = 4 to N = 30" vs "N = 24 to N = 50" (lines 588-589); "8 levels" to "30
  levels" (line 611); fits "R²>0.99" (line 622); example exponent "0.743" (line 631); n = 2.
- Conditions: groups span 8 orders of magnitude; the smallest organism "sets the 'small-organism-bias'" (lines 622-624).
- Cannot do: "the finite-size corrections to the scaling exponent are rather small and the approach to 3/4 is quite
  rapid. The corrections do not include 2/3 (the simple surface/volume scaling) even for networks with very few
  capillaries" (lines 639-640).
- Depends on: P35-50.
- Place: section "Networks with only area-preserving branching", Figures 2-3; lines 542-640.

## P35-52. Finite-size correction, area-increasing network only: exponent below 1, slow logarithmic convergence (X-188)
- What it is: blood must slow from heart to capillaries "to allow for the efficient release and transfer of oxygen",
  and by conservation of flow that slowing "must be accomplished by area-increasing branching". With all levels
  area-increasing, the relation is nearly linear with a logarithmic correction (N = ln Ncap / ln n); the exponent is
  below 1 and approaches 1 from below, much more slowly than the area-preserving case approaches 3/4. "Finite-size
  effects on the scaling exponent are much more important" here.
- Law: Eqs. 18-20 (images); correction goes "like ln(NS+1/NL+1)" against a power-type approach for area-preserving
  (lines 672-679).
- Sizes: n = 2 (line 676).
- Conditions: transition at k̅ = −1, N̅ = N+1 (lines 650-651).
- Cannot do: none stated.
- Depends on: P35-50.
- Place: section "Networks with only area-increasing branching", Figure 4; lines 642-692.

## P35-53. Finite-size correction, mixed network (canonical WBE): fitted exponent about 0.81, above 3/4 (X-188)
- What it is: with area-preserving levels near the heart and area-increasing levels for the last N̅ levels, the sign
  of C1 flips: the log-log curve "will curve down and away" from the 3/4 asymptote as networks get smaller, and a
  straight-line fit gives an exponent above 3/4; the tangent steepens as Ncap decreases. In WBE the transition level
  also sets the smallest mammal: one in which a heartbeat cannot be sustained because pulsatile flow is immediately
  dissipated. With published parameters the finite-size-corrected prediction is "near 0.81".
- Law: Eqs. 21-23 (images). First-order correction "n^−2/3 N̅(n^1/3−1)/ln(Vblood,L/Vblood,S)", "a very weak dependence
  on the branching ratio n" (lines 770-776). Transition level formula is an image (line 783); its inputs: blood
  viscosity μ, density ρ, Korteweg-Moens pulse wave velocity c0, capillary radius rcap and length lcap.
- Sizes: "N̅ = 24 when n = 2 and N̅ = 15 when n = 3" (lines 700-701); smallest mammal "NS = N̅+1 = 25" (n = 2) and "16"
  (n = 3) (line 707); "In a 3 g shrew, Poiseuille flow begins to dominate shortly beyond the aorta"; smallest mammal
  estimated "about 1 g" (lines 705-706); humans "N≈34 levels" (line 823); "ln(10⁸)≈18.4" (line 782); predicted slope
  "near 0.81 for n = 2 and n = 3" (lines 763-764).
- Conditions: WBE's transition level was "determined as the level for which the impedance for reflections matches the
  impedance for dissipation"; "A proper calculation ... should equate the energy loss from reflections to that for
  dissipation while accounting for the attenuation of the wave" (lines 701-702).
- Cannot do: "α≈0.81 ... is not within the 95% confidence intervals for any exponents determined from empirical data
  for metabolic rate in mammals" (lines 800-801). If the model fitted maximal rather than basal rate, the network would
  maximise power output, "contradicting Assumption 6" (lines 797-798).
- Depends on: P35-48, P35-50 to P35-52.
- Place: section "Networks with a transition ...", Figures 5-6, and summary; lines 694-803.

## P35-54. Where the two branching regimes meet: doubts about the transition level, and its effect (X-188)
- What it is: five reasons to doubt WBE's transition level: pulsatile flow in the shrew is unlikely to be attenuated
  immediately past the aorta; attenuation of the pulse across levels is not accounted for (wave number and frequency
  likely change; perfect impedance matching is hard); the transition should be where differential energy losses (not
  impedances) are equal; the calculation depends "in a very sensitive manner" on capillary radius and length; the
  transition is not a step function and "will likely take a few levels". Varying N̅ with the smallest organism fixed:
  the exponent rises from 3/4 (N̅ = 0) to 1 (whole network area-increasing). Spreading the transition over several
  levels "has little effect on the predicted exponent" (a wider transition leaves fewer area-preserving levels, so the
  exponent rises slightly).
- Law: none beyond the above.
- Sizes: capillary radius and length values "differ by as much as a factor of two" (line 834); NS = 25 (n = 2) and 16
  (n = 3); transition spread over "12" and "24" levels, from "β = 2^−1/2 = 0.707 to β = 2^−1/3 = 0.794 over 12 levels
  centered at ... N̅ = 24" (lines 869-873). Transition radius "r_trans≈1 mm" using "μ = 0.004 Ns/m², lcap = 0.08 mm,
  ρ = 1050 kg/m³, c0 = 600 cm/s, rcap = 4 µm" (lines 889-892).
- Conditions: "Addressing these problems will eventually require detailed hydrodynamical calculations and extensive
  knowledge of the cardiovascular system" (line 838).
- Cannot do: changes "too small to restore the 3/4 figure" (lines 812-813).
- Depends on: P35-48, P35-53.
- Place: section "Modifying the transition level ..."; Figures 7-8; lines 817-873.

## P35-55. A branching ratio that grows toward the capillaries lowers the exponent, never to 3/4 (X-188)
- What it is: networks with n = 2 near the heart and n = 3, 4 or 5 for the N̅b levels nearest the capillaries (as Zamir
  and Horsfield data suggest) give exponents "always smaller than for networks with a constant branching ratio"; the
  value "depends non-monotonically on the level at which the branching transition occurs"; "our numerical calculations
  never equal or drop below 3/4".
- Law: networks built backwards from capillaries, area-increasing until radius exceeds r_trans, then area-preserving
  (lines 896-898).
- Sizes: Zamir n = 2 near the aorta; Horsfield n "closer to n = 3 or even slightly greater" for smaller vessels
  (lines 878-879); example N̅b = 10 (line 883); transition "24 levels from the capillaries" for pure 2-branching, "15"
  for pure 3-branching (lines 885-886); vessels "≤1 mm" area-increasing, larger area-preserving (line 914); smallest
  organism 25 levels; 8 orders of magnitude.
- Conditions: uses WBE's transition formula despite doubts, to compare with the canonical model (lines 893-894).
- Cannot do: better parameterisation needs measured branching ratios (casts, imaging) (lines 904-905).
- Depends on: P35-46, P35-53.
- Place: section "Changing branching ratio across levels", Figure 9; lines 875-916.

## P35-56. Comparison with data: measured exponents rise with body mass toward 3/4 from below, the opposite of the mixed model (X-188)
- What it is: on 626 mammals binned by order of magnitude, exponents (cumulative from small, cumulative from large, per
  bin) "tend to increase with increasing body mass" and, where scatter is smallest, approach 3/4 from below: convex
  ln B vs ln M, "most consistent with a finite-size WBE model based on pure area-preserving branching". Mixed networks
  approach 3/4 from above (concave), opposite to the data. Heart and respiratory rate trends also disagree; intraspecific
  data disagree.
- Law: WBE heart rate and respiratory rate "ω∝R∝M^−α/3" (lines 952-953).
- Sizes: "626 mammals" (line 920); predicted heart and respiratory rate exponent "M^−0.27" asymptoting to −1/4 (lines
  955-956); heart rate (26 points) regressions over first three, four, six orders: "−0.33, −0.27, and −0.25";
  respiratory rate (22 points) over first two, three, five, seven orders: "−0.64, −0.44, −0.34, and −0.26" (lines
  951-958); Glazier "29 intraspecific regressions for 14 species", average "α = 0.70", "20 ... smaller than 3/4 and
  only 9 ... larger"; intraspecific ranges span "only half an order of magnitude" (lines 964-966).
- Conditions: "several orders of magnitude in body mass are required to detect curvilinearity from finite-size
  effects" (lines 966-967); "When data is scarce, the confidence intervals become so large that the exponents cannot
  be trusted" (lines 934-935).
- Cannot do: "it would be incautious at this point to assert that the data flatten out at 3/4"; "empirical data ... are
  rather limited. We therefore do not wish to overstate the strength of our conclusions" (lines 940, 970-971).
- Depends on: P35-51, P35-53.
- Place: section "Comparison to Empirical Data", Figure 10; lines 918-972.

## P35-57. Sampling bias toward small species barely changes the exponent (X-188)
- What it is: species body sizes are roughly log-normal and most measured mammals are small; sampling network sizes
  from such a distribution has an effect on the exponent that is "essentially negligible (the exponent is slightly
  lowered)".
- Law: none stated.
- Sizes: Figure S4: "1000 numerically generated data points", n = 2, N̅ = 24, levels from "27" to "44", average "32",
  standard deviation "4"; scatter by factors uniform on "[0.3,1.7]", giving "one order of magnitude scatter"; fitted
  exponent "0.83" without scatter, "0.8" with (lines 1085-1090).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P35-53.
- Place: lines 807-810; Figure S4, lines 1085-1090.

## P35-58. The open riddle: why area-increasing branching must exist, yet the data look area-preserving (X-188)
- What it is: data fit pure area-preserving branching best, but a pure area-preserving network "would theoretically not
  be able to 'slow down' blood flow"; blood is much faster in the aorta than in capillaries, so area-increasing
  branching "must occur somewhere"; Murray's law: "empirical findings squarely place β for small vessels in the
  neighborhood of n^−1/3". A transition below capillary radius is implausible since estimates put it near 1 mm against
  capillary radii "on the order of 1 µm". Conclusion: "some modification of assumptions 2–8 is necessary", within the
  WBE framework (Assumption 1). Measurements needed: number of levels per species, β = rk+1/rk, γ = lk+1/lk, flow
  rates, n = Nk+1/Nk, throughout the body and in more species; asymmetric branching and the cell-slurry flow of small
  vessels are named as further realism.
- Law: none beyond β ≈ n^−1/3 for small vessels (lines 1015-1017).
- Sizes: transition "about 1 mm" vs capillaries "on the order of 1 µm" (lines 1011-1013).
- Conditions: "assuming that this represents the actual curvature in nature" (line 1006).
- Cannot do: "these modifications ... do not fully address the riddles" (lines 1037-1038).
- Depends on: P35-48, P35-56.
- Place: section "Discussion"; lines 974-1041.

---

# X-181. Santamaría and others 2020, "Remodeling of the Microvasculature: May the Blood Flow Be With You", Front Physiol 11:586852 (capillary-pruning-2020)

A review of capillary pruning (regression) and capillary splitting (duplication) driven by blood flow, their cellular
and molecular actors, and tools to study them (lines 83-97). Endothelial apoptosis-driven regression (hyaloid,
mammary involution, luteolysis) "will not be discussed further" (lines 123-125). Plain copy 3753 lines: text 83-1838
(Tables 1-4 are split into one cell per line); reference list from 1839 to the end. Table 2-4 rows are in vitro and
molecular results; only their sizes bearing on the mechanisms are copied; no laboratory procedure is written (rule 6).

## P35-59. Two remodeling modes: pruning removes poorly perfused capillaries, splitting duplicates highly perfused ones (X-181 capillary-pruning-2020)
- What it is: after sprouting forms an immature plexus, remodeling keeps and expands functional capillaries and removes
  redundant or poorly efficient ones: (i) pruning/regression, "the elimination of non-functional capillaries to form a
  functional hierarchically branched network"; (ii) duplication of highly perfused capillaries, "the quick expansion of
  the microvasculature", by intussusception (division of a large lumen) or splitting of tubular capillaries.
  Defective or excessive remodeling worsens perfusion (tumours, myocardial infarction, hypertension, Alzheimer's,
  inflammatory bowel disease, lung dysplasia); impaired responses can leave arteriovenous shunts (AVM).
- Law: none stated.
- Sizes: events occur "in hours to a few days", basement membrane preserved (lines 136-137).
- Conditions: in development and in adult tissues (lines 120-128).
- Cannot do: apoptosis-driven regression not covered (line 125).
- Depends on: none.
- Place: section "Dynamic Microvascular Remodeling ..."; Figure 1; lines 101-134, 1806-1809.

## P35-60. The stages of capillary pruning: flow-driven selection, lumen collapse, cell migration to the higher-flow vessel, empty sleeve (X-181)
- What it is: "Firstly, there is a blood flow-driven selection of the regressing vascular branch"; the low-flow vessel
  constricts (stenosis or collapse); endothelial cells retract, remodel junctions and "migrate intraluminally from the
  regressing segment to the higher-flow adjacent vessel"; they integrate into the neighbour, leaving an "empty sleeve"
  (basement membrane with pericytes), the hallmark of regression. Earlier work had made apoptosis the main actor;
  newer work makes blood flow the driver of cell responses.
- Law: none stated.
- Sizes: regressed segments "increased only slightly and did not accumulate from P4 to P8" in the mouse retina (events
  dynamic, limited lifetime); zebrafish segment regression "in about 24 h" (lines 142-145).
- Conditions: mouse postnatal retina and zebrafish intersegmental vessels (lines 137-138).
- Cannot do: still images limit the analysis (line 143).
- Depends on: P35-62.
- Place: lines 136-145, 501-505.

## P35-61. The stages of capillary splitting: vasodilation, luminal filopodia, cell bridge, pillar, division (X-181)
- What it is: increased flow dilates the vessel; endothelial cells reorganise their cytoskeleton, extend luminal
  filopodia from inter-junctional areas and cross the lumen, forming a cell bridge; a pore forms and is invaded by
  pericytes and myofibroblasts that lay collagen; pillars grow, join, and split the capillary into two parallel vessels.
- Law: none stated.
- Sizes: pore "1–5 μm" (line 152); pillar formation "40 min to few hours after vasodilation" (CAM); full splitting "in
  3 days" (inflamed ear); in the zebrafish caudal vein plexus pillar formation and fusion "in just a few hours"
  (lines 154-156).
- Conditions: vessels with intact basement membrane (line 152).
- Cannot do: "it remains unknown how filopodia grow and fuse under high blood flow that would impose a mechanical
  barrier" (lines 151-152).
- Depends on: P35-63.
- Place: lines 147-159.

## P35-62. Pruning is selected by shear-stress gradients between neighbouring segments, with a relative threshold (X-181)
- What it is: endothelial cells elongate and align along the shear axis; "gradients of shear stress induce endothelial
  cell polarization and directed migration toward the higher blood flow adjacent vessel". Differential flow between
  juxtaposed vessels drives asymmetric cell movement: cells migrate to the high-flow neighbour, "favoring regression and
  pruning of the low blood flow capillaries". Regressing segments show low or reciprocating flow "which decreased
  irreversibly prior to the onset of regression". "The concept that low flow drives pruning and high flow triggers
  splitting is an oversimplification since it is not the magnitude but the gradients of blood flow that rule both".
  Pruning often occurs at H or O (loop) geometries.
- Law: none stated; "linear regression analysis identified a strong correlation between high shear stress values and
  cell polarization" (lines 510-511).
- Sizes: mouse retina simulations: "up to 200 dyn/cm2 at arterioles, 100–150 dyn/cm2 at venules and 200 dyn/cm2 in
  normal capillaries to values near 0 dyn/cm2 in regressing capillaries" (lines 514-515); zebrafish segments at "2.5 and
  10 dyn/cm2" with low or misaligned polarity that still responded to onset of flow (lines 521-523). Table 1 pruning:
  retina p6 "0–1" and "≈0"; zebrafish brain pruned "0.55 ± 0.05" and "0.18 ± 0.02" vs unpruned neighbour "1 ± 0.2" and
  "1"; zebrafish intersegmental vessels "1.2 ± 0.2" (lines 349-419).
- Conditions: "The shear stress threshold to enter the regression program seems variable and depends on relative levels
  on juxtaposed vessel segments indicating the need for spatial shear stress gradients" (lines 519-520). Capillary
  values from simulations rest on assumed input pressures "and may not accurately reflect in vivo" values (lines
  204-205).
- Cannot do: in vivo quantification of capillary shear is "challenging"; most values are computed (lines 511-513); how
  bifurcations affect migration and how pruning happens "in 3D complex networks remains poorly characterized" (525-526).
- Depends on: P35-64.
- Place: section "Blood Flow and Capillary Pruning"; Table 1; lines 161-180, 499-526.

## P35-63. Splitting needs raised flow but starts in local low-shear zones: ramping and gradients (X-181)
- What it is: raised flow is "a prerequisite for initiation of capillary splitting aimed to restore blood flow and
  shear stress in the duplicated segments"; splitting occurs only in perfused areas and rises or falls with drugs that
  raise or lower flow; blocking vasodilation prevents it. Yet pillars form in regions of low shear between high shear at
  the pillar midportion and the wall; paradox explained if high flow is not continuous or follows a period of low flow:
  "sharp gradients of both shear stress and flow promote capillary duplication in areas which normally have very low
  shear stress". Raised flow may act also through circumferential wall stress. Splitting prefers Y and polygonal
  geometries.
- Law: none stated.
- Sizes: sustained flow increase "between 50 and 60%" in the CAM stimulates pillars (lines 531-533); pillar regions
  "less than 1 dyn/cm2" (line 544); zebrafish: "steep drop in shear stress (about 2.5–5 dyn/cm2)" at pillar formation,
  then rising "between 10 and 12.5 dyn/cm2" as splitting proceeds (lines 550-551). Table 1 splitting: zebrafish CVP
  "0.4 and 1" after vs "1.6 and 5" before pillar, "11" at 5 μm, "0.8" nearest; CAM "<0.3 and <0.6"; murine colitis
  "15–45" and "<1" (dead zone); rat muscle "11.4 ± 1.0" before splitting (lines 421-485).
- Conditions: as above.
- Cannot do: "How the increased blood flow induces the endothelial cell intraluminal rearrangements needed for the
  formation of pillars is far from being understood" (lines 540-541).
- Depends on: P35-64.
- Place: section "Blood Flow and Capillary Splitting"; lines 528-551.

## P35-64. Endothelial cells read the time course and spatial gradient of shear, not only its size (X-181)
- What it is: shear stress (tangential force per area; viscosity times shear rate; blood non-Newtonian; red cells shift
  regional shear) is sensed by endothelial cells. Duration, ramping rate and oscillation change responses: long
  disturbed flow promotes inflammatory genes; short changes of direction may drive remodeling shape changes; abrupt but
  not gradual increase raises membrane fluidity. In vitro, elongation and alignment depend on shear and need longer
  exposure; higher laminar shear polarises a larger share of cells against flow; in vivo elongation and polarisation
  against flow correlate with estimated shear, suggesting thresholds. Flow types: laminar, turbulent, pulsatile,
  reciprocating (minimal net forward flow), impinging (stagnation point).
- Law: none stated.
- Sizes: Table 1 physiological: human arteries "1–7", veins "0.6–1.1", branch points "<4" dyn/cm2; mouse embryo "≈5";
  mouse aorta "60–250" (mean postnatal "140", adult "95"); retinal vessels order 1-3 arterial "40–110", venous "25–90";
  CAM arterioles "4.47 ± 2.7", venules "4.65 ± 3.4"; rat skeletal muscle "5.6 ± 0.8" (lines 215-383). Table 2 (in
  vitro): elongation at 10-30 dyn/cm2 over 3-24 h; alignment e.g. 20 dyn/cm2 24 h; PAEC "<12" no alignment, "68"
  orientation "within 10 min"; polarisation "≈50%" at 3 dyn/cm2 15 min, ">60%" at 20 dyn/cm2 4 h, "95%" at 4.4-40.2
  over 24 h (against flow at 18.6 and 40.2), "70–80%" at 14; migration faster "up to 68 dyn/cm2", at "210" cells pushed
  out then migrate upstream "after ∼16.7 h" (lines 628-922). Mouse shear values "much larger" than human (line 1783).
- Conditions: depends on cell type, onset of flow ("in vitro is usually abrupt") and kinetics (lines 604-605).
- Cannot do: none stated.
- Depends on: none.
- Place: sections "Blood Flow Basics" and "Mechanisms ..."; Tables 1-2; lines 182-200, 489-497, 599-610, 628-1073.

## P35-65. Signals beyond flow: VEGF, chemical inhibitors against shunts, tissue tension, interstitial flow (X-181)
- What it is: flow must be coupled with physical, chemical and cellular cues. VEGF (induced in low-perfused regions)
  complements flow in retinal pruning (model). Models of pillar-to-network remodeling predicted "the need of a chemical
  inhibitor to avoid arteriovenous shunts"; flow acts with collective cell migration to keep or avoid bifurcations.
  Models of colitis needed oxygen, metabolites and growth factors besides flow; predicted soluble factors with given
  diffusion and size; nitric oxide is close to them. Stretching the CAM stimulated splitting. Interstitial flow drives
  cell migration toward vessels with higher microvascular pressure and can dissipate morphogen gradients "within hours".
- Law: none stated.
- Sizes: predicted soluble factor "diffusion coefficient between 10–9 and 10–12 m2/s and a molecular mass of 1 to 100
  kD" (lines 569-570); interstitial-flow shear "in the order of 10–3 dyn/cm2"; elongation reported at "5.15 × 10–2 and
  2.15 × 10–1 dyn/cm2" (lines 574-576).
- Conditions: model-based for VEGF and inhibitors (lines 559-562, 566-570).
- Cannot do: how VEGF acts in migration against flow "remains undefined" (line 643).
- Depends on: P35-62, P35-63.
- Place: section "Beyond Blood Flow ..."; lines 553-581, 1640-1643, 1653-1654.

## P35-66. Pruning and splitting as two coordinated sides of one adaptation (X-181)
- What it is: both rely on spatio-temporal shear gradients at particular geometries (capillary-to-larger-vessel
  intersections for pruning, between adjacent capillaries for splitting), coupled with caliber change, driving cell
  migration toward high flow (into the neighbour, or into the lumen); both occur at local low shear yet are driven by
  high flow; both are tuned by chemical and mechanical cues. "Intussusceptive pruning" (non-axial pillar extension)
  shows both together. Proposed as "two different mechanisms ... coordinated in time and space in response to changes
  in tissue oxygen demand and in blood flow distribution", translating flow fluctuations into network adaptation.
- Law: none stated.
- Sizes: none stated.
- Conditions: proposal; "still often considered independent" (line 594).
- Cannot do: shared molecular mechanisms only expected, not shown (line 597).
- Depends on: P35-62 to P35-65.
- Place: section "Common Features ..."; Figure 2; lines 583-597, 1818-1819.

## P35-67. Molecular sensing and transduction of flow into polarised migration (X-181)
- What it is (as stated, without procedure): mechanosensors (PECAM-1/VE-cadherin/VEGFR2 complex; Piezo1 raising
  calcium and acting through nitric oxide; YAP/TAZ; the K+ channel Kir2.1) respond fast and act as upstream regulators of
  alignment and polarisation needed for pruning; non-canonical Wnt sets the vessels' sensitivity to shear; BMP9 with the
  primary cilium prevents regression under low shear; loss of BMP-SMAD1/5 reduces regression with loops and AV
  malformations under high flow; endoglin couples flow cues to migration (its loss: AV shunts); Notch acts on
  vasoconstriction, flow and junction mobility; Rac1 gradients (laminar, not disturbed flow) are needed for regression;
  short reciprocating flow reduces junctional VE-cadherin, which may free cells to leave a regressing segment. For
  splitting: eNOS and nitric oxide (downstream of Klf2 and glycocalyx) are needed for filopodia and splitting; an
  MT1-MMP/TSP1/eNOS axis promotes splitting in colitis; VEGF at high dose gives dysfunctional split capillaries.
- Law: none stated.
- Sizes: Table 3 timings, e.g. Piezo1 calcium peaks at "20" dyn/cm2 "10 min"; Rac1 polarised at "15" dyn/cm2 "30 min";
  Notch1 mRNA maximal at "20" dyn/cm2 "24 h" (lines 1081-1379); Rac1 gradients at "15 dyn/cm2" laminar (line 1638).
- Conditions: mostly loss-of-function results in mouse retina, zebrafish and mouse colitis (Table 4, lines 1480-1616).
- Cannot do: "far from being complete" (line 1660); splitting has "no optimal in vitro model" (line 1645).
- Depends on: P35-62, P35-63.
- Place: Tables 3-4 and text; lines 1075-1670.

## P35-68. Study tools named: single-cell imaging, segment-based flow models, flow chips (X-181)
- What it is: since remodeling depends on local gradients, it "cannot be analyzed in bulk approaches but at single cell
  level"; reporters for Golgi and nucleus give cell polarity; confocal 3D analysis counts empty sleeves and pillars;
  segment-based (discontinuous) flow models such as PolNet compare neighbouring segments; flow chips with H and Y
  geometries and controlled gradients are proposed to tune boundary conditions models need. (Device-making detail not
  copied, rule 6.)
- Law: none stated.
- Sizes: microfluidic channels "tens to thousands of micrometers", at least one dimension "smaller than 1 mm"; needle
  templates limited to "60–200 μm"; perfusion "more than 1 week" (lines 1744-1797).
- Conditions: continuous flow models give only fluctuation and pressure-drop information (line 1721).
- Cannot do: how direction, slope and size of shear gradients act on cells "needs still to be understood" (1770-1771).
- Depends on: P35-62.
- Place: section "New Methodological Approaches ..."; lines 1672-1802.

---

## Packet table, completed

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-189 | secomb-hemodynamics-2016 | 2105 | 1-2105 | 26 (P35-1 to P35-26) |
| X-186 | pries-secomb-physiology | 847 | 1-847 | 17 (P35-27 to P35-43) |
| X-188 | savage-deeds-fontana-2008 | 1586 | 1-1586 (equations are images, absent) | 15 (P35-44 to P35-58) |
| X-181 | capillary-pruning-2020 | 3753 | 1-1838 (text, tables); 1839-3753 reference list identified, not read line by line | 10 (P35-59 to P35-68) |
