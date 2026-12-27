// vision: find people in frames with Apple Vision (macOS 14 or later, no download).
//
//   swiftc -O vision.swift -o vision
//   ./vision people out/ frames/walk/*.jpg     one mask for each person: NAME_1.png, NAME_2.png
//   ./vision body   out/ frames/walk/*.jpg     one soft mask for everybody: NAME.png
//   ./vision object out/ frames/anime/*.jpg    the main thing in front, also for drawings: NAME.png
//   ./vision pose   frames/walk/*.jpg          joints of every person, one JSON line for each frame
//   ./vision faces  frames/walk/*.jpg          face boxes with a sharpness score, one JSON line each
//
// Positions run from 0 to 1, from the top left.
import CoreImage
import Foundation
import Vision

let arguments = Array(CommandLine.arguments.dropFirst())
let jobs = ["people", "body", "object", "pose", "faces"]
guard let job = arguments.first, jobs.contains(job), arguments.count > 1 else {
    print("usage: vision people|body|object OUT FRAME... | vision pose|faces FRAME...")
    exit(2)
}
let writesMasks = ["people", "body", "object"].contains(job)
let out = writesMasks ? URL(fileURLWithPath: arguments[1]) : nil
let files = Array(arguments.dropFirst(writesMasks ? 2 : 1))
if let out { try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true) }

let context = CIContext()
let grey = CGColorSpaceCreateDeviceGray()
let joints: [(String, VNHumanBodyPoseObservation.JointName)] = [
    ("nose", .nose), ("neck", .neck), ("left_shoulder", .leftShoulder), ("right_shoulder", .rightShoulder),
    ("left_elbow", .leftElbow), ("right_elbow", .rightElbow), ("left_wrist", .leftWrist),
    ("right_wrist", .rightWrist), ("hips", .root), ("left_knee", .leftKnee), ("right_knee", .rightKnee),
    ("left_ankle", .leftAnkle), ("right_ankle", .rightAnkle),
]

@Sendable func write(_ mask: CVPixelBuffer, _ name: String) throws {
    let url = out!.appendingPathComponent(name + ".png")
    try context.writePNGRepresentation(of: CIImage(cvPixelBuffer: mask), to: url, format: .L8, colorSpace: grey)
}

/// The result of one frame as a JSON object, or nil for the mask jobs.
@Sendable func look(at file: String) throws -> [String: Any]? {
    let url = URL(fileURLWithPath: file)
    let name = url.deletingPathExtension().lastPathComponent
    let handler = VNImageRequestHandler(url: url)
    switch job {
    case "people":
        let request = VNGeneratePersonInstanceMaskRequest()
        try handler.perform([request])
        guard let found = request.results?.first else { return nil }
        for person in found.allInstances {
            let mask = try found.generateScaledMaskForImage(forInstances: [person], from: handler)
            try write(mask, "\(name)_\(person)")
        }
    case "body":
        let request = VNGeneratePersonSegmentationRequest()
        request.qualityLevel = .accurate
        request.outputPixelFormat = kCVPixelFormatType_OneComponent8
        try handler.perform([request])
        if let mask = request.results?.first?.pixelBuffer { try write(mask, name) }
    case "object":
        let request = VNGenerateForegroundInstanceMaskRequest()
        try handler.perform([request])
        guard let found = request.results?.first else { return nil }
        try write(found.generateScaledMaskForImage(forInstances: found.allInstances, from: handler), name)
    case "pose":
        let request = VNDetectHumanBodyPoseRequest()
        try handler.perform([request])
        let people = (request.results ?? []).compactMap { person -> [String: [Double]]? in
            guard let points = try? person.recognizedPoints(.all) else { return nil }
            var seen: [String: [Double]] = [:]
            for (label, joint) in joints {
                if let p = points[joint], p.confidence > 0.15 {
                    seen[label] = [Double(p.location.x), 1 - Double(p.location.y), Double(p.confidence)]
                }
            }
            return seen
        }
        return ["frame": file, "people": people]
    default:
        let request = VNDetectFaceCaptureQualityRequest()
        try handler.perform([request])
        let faces = (request.results ?? []).map { face -> [String: Double] in
            let box = face.boundingBox
            return [
                "x": box.midX, "y": 1 - box.midY, "width": box.width, "height": box.height,
                "sharp": Double(face.faceCaptureQuality ?? 0), "turn": face.yaw?.doubleValue ?? 0,
            ]
        }
        return ["frame": file, "faces": faces]
    }
    return nil
}

var results = [[String: Any]?](repeating: nil, count: files.count)
let lock = NSLock()
DispatchQueue.concurrentPerform(iterations: files.count) { i in
    autoreleasepool {
        do {
            let result = try look(at: files[i])
            lock.withLock { results[i] = result }
        } catch {
            FileHandle.standardError.write(Data("\(files[i]): \(error.localizedDescription)\n".utf8))
        }
    }
}
for result in results.compactMap({ $0 }) {
    let line = try JSONSerialization.data(withJSONObject: result, options: [.sortedKeys, .withoutEscapingSlashes])
    print(String(decoding: line, as: UTF8.self))
}
